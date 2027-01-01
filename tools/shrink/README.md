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
- `st.py` computes the size of a format read in place, with Huffman codes chosen by context and blocks of 16 or
  32 words. It does not write the format.
