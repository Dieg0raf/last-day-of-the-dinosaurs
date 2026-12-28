# Guide for whoever carries on with this game

Read this first, person or coding agent. It covers version 3, as of 2026-12-27.

## What the game should be

The owner's wishes, in order:

1. Fun first. A stranger should be wowed.
2. As realistic as possible: real physics, real damage, dinosaurs that look, walk and behave like animals.
3. A little thinking. No marker to follow, clear goals, never very hard.
4. Third person, with cool armour to choose from.
5. Many dinosaurs in view, and more things to find than trees.
6. Smooth play. Never trade graphics for speed: make the same picture cheaper instead.

## Where it stands

Version 3 can be played from start to end. It added the five problems, the map and scope, animal behaviour, new bodies and walks, a new sky, the impact film, the deaths, and an ending where you have to dodge.

Not checked yet:

- Nobody has listened to the sounds of the falling rocks.
- How hard the five problems and the new ending feel to people. All full runs so far were by the scripted player, which knows the answers.

Known weak spots:

- **Right after the impact film, a panicking herd animal can knock you out of the shade**, and the heat then kills you if you don't step back at once. The film places a small herd 17 metres or more from your rock (`cast` in `rust/src/stage.rs`) and lets it go one second into the last shot, so the animals run past just as you get control back. Seen once in four runs. Starting them further away, or making them run away from you, should fix it.
- A faint comb pattern on the storm cloud when you zoom in.
- Lying animals stay level on a slope.
- Dust from a herd can hide the animals.
- The ground around the gate is a little bare.
- Some numbers are our own guesses, not from a paper. `IMPACT-NUMBERS.md` marks each one.

An idea nobody has started: a shot of the 4.5 km high sea wave in the film (the source is in `IMPACT-NUMBERS.md`).

## How it fits together

No framework and no build step for the page. `index.html` loads plain scripts in order, and everything hangs off one object, `LA`. It must keep working when somebody double-clicks `index.html`, so: no network calls, no modules, and all data inside `data/*.js`.

| Part | Where |
|---|---|
| Story, phases, saving | `js/story.js` |
| The five problems | `js/sites.js`, with the places themselves in `js/places.js` |
| Words, menus, compass, warnings | `js/ui.js`; the map in `js/sketch.js` |
| One frame of the picture | `js/render.js` and `js/shaders-*.js` |
| Sky and far mountains | `js/sky.js`, `js/horizon.js` |
| The laws of the explosion | `js/blast.js`. The film and the cloud over the valley (`js/plume.js`) both use it |
| Impact film and deaths | `js/show.js` |
| Falling rocks | `rust/src/rocks.rs`, drawn by `js/shaders-hits.js` |
| Animals | `rust/src/animal.rs` (bodies and gait), `brain.rs` (behaviour), `species.rs` (measurements) |
| What the impact does to living things | `rust/src/stage.rs`, formulas in `impact.rs` |
| Costumes | `js/suits.js` and `data/h_*.js` |

JavaScript talks to Rust through `C.command(number, a, b, c)` and reads one array back from `C.out()`. Both are in `rust/src/lib.rs`: the `match` in `command` shows what each number does.

## Change the simulation

Install Rust, then once: `rustup target add wasm32-unknown-unknown`.

```sh
cd rust
cargo test --release      # 29 tests, a few seconds
sh build.sh               # writes js/core-wasm.js; never edit that file by hand
```

**How hard the ending is** is set by the constants near the top of `rust/src/rocks.rs`: `WAVES`, `SPREAD`, `MISS` and `HARM`. Measure a change with 200 tries for each way of playing:

```sh
cargo test --release how_hard -- --ignored --nocapture
```

| Way of playing | Survives now |
|---|---|
| Stands still | 2% |
| Walks in a circle | 26% |
| Sprints in a circle | 41% |
| Sprints straight ahead at the warning | 36 to 56% |
| Runs away from the rock at the warning | 93 to 98% |

## Test the game in a browser

```sh
cd tools
npm install && npx playwright-core install chromium firefox
node test/play.cjs box,drop,river 3                      # plays the whole game, several minutes
FROM=3 node test/play.cjs box 3                          # only the ending
node test/film.cjs .. out/film.jpg                       # plays the film, counts dropped frames
node test/studio.cjs .. out/camp.jpg '{"w":1280,"h":720,"shots":[{"cam":[-30,0,430,0,0,0,0.9],"up":2}]}'
```

Put `BROWSER=firefox` in front of a line to use Firefox. Always test both: the owner plays in a Firefox-based browser. The five sites are `box`, `kill`, `den`, `drop` and `river`; any three finish the game. The top of `test/studio.cjs` explains every setting for the camera. Judge the pictures, not the code.

`tools/lab/lab.cjs` photographs one animal in many poses on a plain floor. Build its helper first: `cd rust && cargo build --release --example lab`.

## Redraw the impact film

Only needed after a change in `js/blast.js` or `tools/film/`. The final quality takes about 1 hour 40 minutes on an Apple M5. You need `ffmpeg` with SVT-AV1, x264 and ProRes, and `zsh`.

```sh
cd tools
node film/still.cjs .. out/look.jpg 3 entry:2 contact:3 travel:4      # a quick look at single moments
for s in entry contact travel; do node film/render.cjs .. out/parts $s; done
zsh film/join.sh "$PWD/out/parts" ../film
```

A stopped render carries on where it was. `W=640 H=360 FPS=10 N=1` gives a fast draft; keep drafts in another folder.

## Rules

- Every physics or animal number needs a source that was really opened. Put it in `IMPACT-NUMBERS.md` or `CREDITS.md`, and say so when a number is a guess.
- Models, textures and sounds: only CC0 or CC BY from the person who made them, with credit in `CREDITS.md` (costumes in `js/suits.js` too). Nothing taken out of other games or films.
- This repository is public. No personal details, company names or paths from somebody's computer in code, pictures or commits.
- Work on a branch and open a pull request. The owner does the merging: `main` is what the public page plays, so a merge publishes.

## What is not here

The original models, and the scripts that cut, painted and packed them into `data/`, are not in this repository. `CREDITS.md` links to every original. Without them you can still change how an animal moves, stands and behaves (`rust/src/`), but not its shape or skin.
