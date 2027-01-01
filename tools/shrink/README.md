# How small can the dictionaries be?

Experiments, not used by the library. No trained model: a predictor that learns from the entries it has
already unpacked, and one dictionary used to predict another. Every packed file was unpacked and compared
with its entries.

| Dictionary | Now | Packed, unpacked before use | Read in place |
|---|---|---|---|
| Kokoro US | 1,914 KB | 565 KB | 765 KB |
| Kokoro US and UK | 3,981 KB | 809 KB | 1,283 KB |
| English US and UK, word lists only | 1,110 KB | 402 KB | 651 KB |
| Japanese, words | 5,612 KB | 1,191 KB | not measured |
| Japanese, connection costs | 2,253 KB | 933 KB | not measured |
| Mandarin, words | 1,144 KB | 394 KB | not measured |
| Cantonese, words | 793 KB | 246 KB | not measured |
| Thai, words | 895 KB | 168 KB | not measured |

- `en.cpp` and `cj.cpp` (with `cm.h`) pack and unpack. They use floating point, so a real version needs whole
  numbers to unpack the same everywhere. Unpacking took 1 to 21 seconds on one server core.
- `st.py` was the first estimate of a format read in place; `lex3.rs` is that format as a prototype.

## The format read in place (`lex3.rs`)

Each block of words is unpacked on its own. A second dictionary stores only how it differs from the first.
Every entry was read back and compared; no unlisted word was found. The index is counted, not yet written to a file.

| Dictionary | Now | Blocks of 16 | Blocks of 8 |
|---|---|---|---|
| Kokoro US | 1,914 KB | 612 KB | 696 KB |
| Kokoro UK, on top of US | 2,067 KB | 275 KB | 323 KB |
| English US, word list | 561 KB | 403 KB | |
| English UK, on top of US | 548 KB | 53 KB | |

One lookup on a server core: 1.5 us now; 12.7 us (blocks of 16) or 8.1 us (blocks of 8) for Kokoro US,
19.5 and 12.0 us for Kokoro UK. A Kokoro sentence takes 48 us now, and the new lookups add up to about 47 us for a
sentence whose words are all new.
