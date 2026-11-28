//! Model packs, tested with tiny packs built here: no published pack is
//! needed (the `diac-ar` and `diac-he` packs were withdrawn; see
//! `docs/architecture.md` for building one with `tools/model_packs/`).
//!
//! The weights are chosen by hand so that the outcome is known: the Arabic
//! ("sarf") pack passes each letter's embedding straight to the classifier,
//! so its marks depend on the letter; the Hebrew ("nakdimon") pack gives
//! every letter the classes its biases pick.

use uccharan::{Lang, Phonemizer};

/// A tensor: name, shape, values (row-major).
type T = (String, Vec<usize>, Vec<f32>);

fn zeros(name: &str, shape: &[usize]) -> T {
    (
        name.to_string(),
        shape.to_vec(),
        vec![0.0; shape.iter().product()],
    )
}

fn values(name: &str, shape: &[usize], v: &[f32]) -> T {
    assert_eq!(shape.iter().product::<usize>(), v.len(), "{name}");
    (name.to_string(), shape.to_vec(), v.to_vec())
}

/// A `.ucd` model pack with the sections `META`, `VOCB` and `TNSR`.
fn pack(meta: &[(&str, &str)], vocab: &[(&str, u32, &str)], tensors: &[T]) -> Vec<u8> {
    let meta: String = meta.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let vocab: String = vocab
        .iter()
        .map(|(table, id, s)| {
            let cps: Vec<String> = s.chars().map(|c| format!("{:x}", c as u32)).collect();
            format!("{table}\t{id}\t{}\n", cps.join("+"))
        })
        .collect();
    // TNSR: the index, then each tensor's data, 4-byte aligned.
    let index_len: usize = 4 + tensors
        .iter()
        .map(|(n, s, _)| 1 + n.len() + 2 + 4 * s.len() + 8)
        .sum::<usize>();
    let mut at = index_len.next_multiple_of(4);
    let mut index = (tensors.len() as u32).to_le_bytes().to_vec();
    let mut data = Vec::new();
    for (name, shape, v) in tensors {
        index.push(name.len() as u8);
        index.extend_from_slice(name.as_bytes());
        index.push(0); // 32-bit floats
        index.push(shape.len() as u8);
        for d in shape {
            index.extend_from_slice(&(*d as u32).to_le_bytes());
        }
        index.extend_from_slice(&(at as u32).to_le_bytes());
        index.extend_from_slice(&((4 * v.len()) as u32).to_le_bytes());
        for x in v {
            data.extend_from_slice(&x.to_le_bytes());
        }
        at += 4 * v.len();
    }
    index.resize(index_len.next_multiple_of(4), 0);
    let tnsr = [index, data].concat();
    let sections: [(&[u8; 4], &[u8]); 3] = [
        (b"META", meta.as_bytes()),
        (b"VOCB", vocab.as_bytes()),
        (b"TNSR", &tnsr),
    ];
    let mut out = b"UCD1".to_vec();
    out.extend_from_slice(&(sections.len() as u32).to_le_bytes());
    let mut off = 8 + 12 * sections.len();
    for (tag, body) in &sections {
        out.extend_from_slice(*tag);
        out.extend_from_slice(&(off as u32).to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        off += body.len();
    }
    for (_, body) in &sections {
        out.extend_from_slice(body);
    }
    out
}

/// An Arabic diacritiser of width 2: ك and ب get a fatha, ت a kasra.
fn arabic() -> Vec<u8> {
    let d = 2;
    let id = [1.0, 0.0, 0.0, 1.0];
    let mut t = vec![
        values(
            "char_emb",
            &[4, d],
            &[0.0, 0.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0],
        ),
        zeros("diac_emb", &[1, d]),
        zeros("pos.inv_freq", &[d / 2]),
        values("pos.scale", &[1], &[1.0]),
        values("res_ln.w", &[d], &[1.0, 1.0]),
        zeros("res_ln.b", &[d]),
        // Classes: padding, fatha, kasra.
        values("fc.w", &[d, 3], &[0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        zeros("fc.b", &[3]),
    ];
    for k in 0..3 {
        t.push(values(&format!("dense.{k}.w"), &[d, d], &id));
        t.push(zeros(&format!("dense.{k}.b"), &[d]));
    }
    for k in 0..4 {
        t.push(values(&format!("conv.{k}.w"), &[d, d, 1], &id));
        t.push(zeros(&format!("conv.{k}.b"), &[d]));
    }
    let b = "block.0";
    for f in ["ffm1", "ffm2"] {
        for (n, s) in [
            ("ln.w", vec![d]),
            ("ln.b", vec![d]),
            ("w1", vec![d, d]),
            ("b1", vec![d]),
        ] {
            t.push(zeros(&format!("{b}.{f}.{n}"), &s));
        }
        t.push(zeros(&format!("{b}.{f}.w2"), &[d, d]));
        t.push(zeros(&format!("{b}.{f}.b2"), &[d]));
    }
    for n in [
        "attn.ln.w",
        "attn.ln.b",
        "ccm.ln.w",
        "ccm.ln.b",
        "post.w",
        "post.b",
    ] {
        t.push(zeros(&format!("{b}.{n}"), &[d]));
    }
    for n in ["q", "k", "v", "o"] {
        t.push(zeros(&format!("{b}.attn.{n}"), &[d, d]));
    }
    // GRUs: d -> 2 (GLU to 1) -> 1 -> d.
    for (g, inp, h) in [("gru1", d, 2), ("gru2", 1, 1), ("gru3", 1, d)] {
        t.push(zeros(&format!("{b}.ccm.{g}.W"), &[2, 3 * h, inp]));
        t.push(zeros(&format!("{b}.ccm.{g}.R"), &[2, 3 * h, h]));
        t.push(zeros(&format!("{b}.ccm.{g}.B"), &[2, 6 * h]));
    }
    t.push(values(&format!("{b}.ccm.bn.scale"), &[1], &[1.0]));
    t.push(zeros(&format!("{b}.ccm.bn.shift"), &[1]));
    pack(
        &[
            ("kind", "model"),
            ("lang", "diac-test-ar"),
            ("task", "diacritise"),
            ("language", "ar"),
            ("arch", "sarf"),
            ("heads", "1"),
            ("blocks", "1"),
        ],
        &[
            ("input", 0, " "),
            ("input", 1, "ك"),
            ("input", 2, "ت"),
            ("input", 3, "ب"),
            ("hint", 0, ""),
            ("target", 0, "_"),
            ("target", 1, "\u{64e}"),
            ("target", 2, "\u{650}"),
        ],
        &t,
    )
}

/// A Hebrew diacritiser of width 2 whose biases give every letter that can
/// take them a patah and a shin dot, and no dagesh.
fn hebrew() -> Vec<u8> {
    let d = 2;
    let mut t = vec![
        zeros("emb", &[7, d]),
        zeros("dense.w", &[d, d]),
        zeros("dense.b", &[d]),
        zeros("N.w", &[d, 2]),
        values("N.b", &[2], &[0.0, 1.0]),
        zeros("D.w", &[d, 2]),
        values("D.b", &[2], &[1.0, 0.0]),
        zeros("S.w", &[d, 2]),
        values("S.b", &[2], &[0.0, 1.0]),
    ];
    for l in ["l0.f", "l0.b", "l1.f", "l1.b"] {
        t.push(zeros(&format!("{l}.W"), &[d, 4 * d]));
        t.push(zeros(&format!("{l}.b"), &[4 * d]));
        t.push(zeros(&format!("{l}.U"), &[d, 4 * d]));
    }
    pack(
        &[
            ("kind", "model"),
            ("lang", "diac-test-he"),
            ("task", "diacritise"),
            ("language", "he"),
            ("arch", "nakdimon"),
            ("units", "2"),
            ("other", "x"),
            ("numeral", "0"),
            ("niqqud-letters", "של"),
            ("dagesh-letters", "ל"),
            ("sin-letters", "ש"),
        ],
        &[
            ("input", 0, " "),
            ("input", 1, "x"),
            ("input", 2, "0"),
            ("input", 3, "ש"),
            ("input", 4, "ל"),
            ("input", 5, "ו"),
            ("input", 6, "ם"),
            ("niqqud", 0, ""),
            ("niqqud", 1, "\u{5b7}"),
            ("dagesh", 0, ""),
            ("dagesh", 1, "\u{5bc}"),
            ("sin", 0, ""),
            ("sin", 1, "\u{5c1}"),
        ],
        &t,
    )
}

#[cfg(feature = "models")]
#[test]
fn arabic_model_pack_restores_marks_by_letter() {
    let bytes = arabic();
    assert!(uccharan::model::is_model_pack(&bytes));
    let m = uccharan::model::ModelPack::parse(&bytes).unwrap();
    assert_eq!(m.meta("arch"), Some("sarf"));
    let p = Phonemizer::new();
    assert!(!p.has_diacritiser(Lang::Ar));
    assert_eq!(p.diacritise("كتب", Lang::Ar), None);
    assert_eq!(p.load_pack(bytes.clone()).unwrap(), "diac-test-ar");
    assert!(p.has_diacritiser(Lang::Ar));
    assert_eq!(
        p.diacritise("كتب", Lang::Ar).unwrap(),
        "ك\u{64e}ت\u{650}ب\u{64e}"
    );
    // Written marks are kept; text the model does not read is copied.
    assert_eq!(
        p.diacritise("كُتب books 12", Lang::Ar).unwrap(),
        "كُت\u{650}ب\u{64e} books 12"
    );
    // A truncated pack is an error, not a panic.
    assert!(Phonemizer::new()
        .load_pack(bytes[..bytes.len() / 2].to_vec())
        .is_err());
}

#[cfg(feature = "models")]
#[test]
fn hebrew_model_pack_points_the_letters_that_take_each_mark() {
    let p = Phonemizer::new();
    assert!(!p.has_diacritiser(Lang::He));
    assert_eq!(p.load_pack(hebrew()).unwrap(), "diac-test-he");
    assert!(p.has_diacritiser(Lang::He));
    assert_eq!(
        p.diacritise("שלום", Lang::He).unwrap(),
        "ש\u{5c1}\u{5b7}ל\u{5b7}ום"
    );
    // A pointed word is kept as written; other text is copied.
    assert_eq!(
        p.diacritise("שָׁלוֹם and 12", Lang::He).unwrap(),
        "שָׁלוֹם and 12"
    );
}

#[cfg(not(feature = "models"))]
#[test]
fn model_packs_need_the_feature() {
    for bytes in [arabic(), hebrew()] {
        let e = Phonemizer::new().load_pack(bytes).unwrap_err();
        assert!(e.contains("models"), "{e}");
    }
    assert!(!Phonemizer::new().has_diacritiser(Lang::Ar));
}
