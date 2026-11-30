# w01 why

The sealed 05.01 pack was made by stock a823.
Its pack and prompt bytes name the return file `.workshop/returns/90.50.10.1701.05.01.md` at the git root.
This model's pages and grant live under `space/`.
The code repo is the parent (`repo: ..`).
A return at the git root would sit outside that space.
The draft already records `model return root: space`.

Copy a823 into `space/wf-model/` and leave `handed-in/` untouched.
The source pin stays `a823ee284574be3d9f6247925b9088137a27a539`.
The copy accepts `space/.workshop/returns/<page>.05.<NN>.md` when that draft field is `space` and the branch is a granted model worker (`throwaway/model-pong/grok1` or `throwaway/model-pong/grok2`).
New packs on those branches print that path.
Packs without the field keep the stock path.
Branch, start, may-touch, and pack-hash checks stay as they are.
The sealed pack bytes are not rewritten.
