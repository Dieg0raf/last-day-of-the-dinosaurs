# Last Day of the Dinosaurs

A 3D dinosaur game that runs in your browser. The game itself is called **The Last Afternoon**.

**[Play it here](https://dieg0raf.github.io/last-day-of-the-dinosaurs/)** (about 75 MB, so the first load takes a moment)

![The White Knight costume](pictures/white-knight.jpg)

You are 66 million years in the past. The asteroid lands in nineteen minutes, and the gate home has no power. Walk past the herds, take three power cells from stations near a Tyrannosaurus and a raptor pack, watch the impact, and get home alive.

![Caught by the Tyrannosaurus](pictures/rex.jpg)

## Controls

| Key | What it does |
|---|---|
| W A S D | Walk |
| Mouse | Look around |
| Shift | Run |
| Space | Jump |
| C | Crouch |
| E | Use |
| F | Throw a flare |
| M | Map |
| Right mouse button or Z | Zoom |
| P | Pause |

Pick one of seven costumes from the title screen or the pause menu. There are touch controls for phones too.

## What is real

The asteroid is 12 km wide and lands at 72,000 km/h. The heat, earthquake and falling rock arrive when published impact studies say they would. The papers are listed in [CREDITS.md](CREDITS.md).

One liberty: you watch from 475 km away, where nobody would really have survived.

## Run it on your own computer

Download this repository and open `index.html`. There is nothing to install.

## How it is made

- `rust/` is the simulation: animals, plants, physics, the player and the impact. It is compiled to WebAssembly.
- `js/` draws the picture with WebGL2, makes the sound, and runs the story and menus.
- `data/` holds the models and textures, packed for the web.

To change the simulation, install Rust, run `rustup target add wasm32-unknown-unknown`, then run `sh rust/build.sh`. It rewrites `js/core-wasm.js`.

## Credits

The 3D models, photographs and font were made by other people and keep their own licences. Everyone is named in [CREDITS.md](CREDITS.md) and inside the game under "Credits and sources".
