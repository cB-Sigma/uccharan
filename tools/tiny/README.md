# Dictionaries as a small model and its corrections (experiment)

A recurrent letter-to-sound model is trained on a whole dictionary; what it gets wrong is
arithmetic-coded with the model's own probabilities. `predict.py` trains and reports the size of the
corrections, `rebuild.py` codes a sample of words and rebuilds them from letters, model and
corrections alone. Run from the repository root (needs PyTorch):

    mkdir -p build/tiny && cargo run --release -p uccharan-lexgen -- dump > build/tiny/dump.tsv
    python tools/tiny/predict.py cmu 96 24     # words | hidden size | minutes; or kok
    python tools/tiny/rebuild.py cmu 96

2026-12-30, 24 minutes on two CPU threads, 166 k weights: CMUdict (126 k words) 2.65 bits a word,
misaki US (184 k words) 2.73 bits a word, 400 of 400 sampled words of each rebuilt exactly. The
weights were 32-bit floats; 8-bit weights, integer arithmetic (the same result on every machine) and
the test whether a word is in the dictionary are still to be done.
