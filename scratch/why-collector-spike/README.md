# Why collector spike

A small Rust tool. It reads markdown face files, indexes the important words, and suggests pages with their face 04 why lines.

It is not part of wf. It is not in the Workshop workspace. It does not write pages.

The pages are the source. The text it prints is derived. Delete that text and run the tool again. The next print is built only from the pages.

## Run

From this folder:

```bash
cargo test
cargo run -- index tests/fixtures/pages
cargo run -- suggest tests/fixtures/pages what is my name
cargo run -- type tests/fixtures/pages timer recipes
cargo run -- web tests/fixtures/pages
```

`suggest` takes the words as you would type them. Filler words (`the`, `a`, `is`) are dropped. If nothing important remains, it prints `no page matched`. It does not guess a page.

A match returns the page address and each face 04 `why:` line, copied. If the page has no face 04 why line, it prints `hole: no face 04 why line`. It does not invent a sentence.

## What a file name means

`10.11.21.0013.common-questions.04.draft.md`

- `10.11.21.0013` is the page.
- `common-questions` is the title.
- `04` is the face.
- `draft` is a tail. The tool does not act on it.

A card is a `##` heading. Field lines come first, then a blank line, then the body. The why is the `why:` field. A `why:` that sits inside another field's value is not the why. Face 08 links are `target:` fields.

## The connect web

Two kinds of line:

- `written` — face 08 has `target:` in both directions.
- `one-way` — only one direction is written. The tool does not add the other side.
- `shared-word` — two pages share a key word inside a `why:` line. This is a finder. It is not a face 08 link.

The word `why` itself is a question word, so it does not tie every page together.

## Words

The word lists are a reading of `crates/ask/src/lib.rs` (ruling R11). They live in `src/words.rs` only. They are not a new law. A non-ASCII byte is reported and that file is skipped (decision D04). A CR is dropped so a Windows line ending counts as a newline.

## Score

`score 4/4` means every typed important word was found, and the top number is the sum of their weights. A key word weighs 2. A linking word or a question word weighs 1. Ties break toward the page whose why line holds more of the matched key words, then by address.

## As you type

`type` prints one block per important word, in order. Filler words do not get a block. Each block is the ranking after that word, the why lines of those pages, and the edges that run between those pages only. The rest of the library stays in the index. It is not drawn until a typed word reaches it.

A later word can add a page or a `shared-word` line. It cannot change the text of a why line. That text is still the line on the page.

## What this spike does not do

- It does not write a book, a face, or a link.
- It does not seat a page.
- It does not watch the folder in the background. Each command rereads the pages.
- It does not use SQLite. That store is drawn in the design note and not built.
- It does not add locks or sign-in.
