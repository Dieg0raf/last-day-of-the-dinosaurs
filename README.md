# Last Day of the Dinosaurs

A 3D dinosaur game that runs in your browser. The game itself is called **The Last Afternoon**.

**[Play it here](https://dieg0raf.github.io/last-day-of-the-dinosaurs/)** (about 90 MB, so the first load takes a moment, and 23 MB more for the film of the impact)

![The asteroid's impact, drawn from published impact physics](pictures/impact.jpg)

You are 66 million years in the past. The asteroid lands in nineteen minutes, and the gate home has no power. Five power cells came down in the valley and none of them landed well. Any three will do.

There is no marker to follow. Look over the valley through a field scope, mark what you find on a hand-drawn map, and work out how to get each cell. A charging Triceratops, the wind, a flare or a swinging tail can all help. Then find shade, watch the impact, and stay alive under the falling rocks until the gate opens.

![An Alamosaurus beside a supply drop that hangs in a tree](pictures/valley.jpg)

## Controls

| Key | What it does |
|---|---|
| W A S D | Walk |
| Mouse | Look around |
| Right mouse button or Z | Field scope |
| E | Hold to use something, or to mark it on your map |
| Shift | Run |
| Space | Jump |
| C | Crouch |
| F | Flare, hold to aim |
| M | Map |
| H | Hint |
| P | Pause |

Pick one of seven costumes from the title screen or the pause menu. There are touch controls for phones too. "Skip to the impact" on the title screen goes straight to the last part.

![Waiting for the gate to open while rocks fall](pictures/gate.jpg)

![The White Knight costume](pictures/white-knight.jpg)

## What is real

The asteroid is 12 km wide and lands at 72,000 km/h. The fireball, the heat, the earthquake, the cloud of thrown rock and the falling stones follow published impact studies. Every number, its formula, its source and every place where the game bends the truth is in [IMPACT-NUMBERS.md](IMPACT-NUMBERS.md).

One liberty: you watch from 475 km away, where nobody would really have survived.

## Run it on your own computer

Download this repository and open `index.html`. There is nothing to install.

## How it is made

- `rust/` is the simulation: animals, plants, physics, the player and the impact. It is compiled to WebAssembly.
- `js/` draws the picture with WebGL2, makes the sound, and runs the story and menus.
- `data/` holds the models and textures, packed for the web.
- `film/` is the film of the impact. `tools/film/` is the code that drew every frame of it.
- `tools/` also has a scripted player that finishes the whole game, and a photo studio for judging pictures.

To carry on building it, read [AGENTS.md](AGENTS.md). It says how to build, test and redraw everything, and what is still weak.

## Credits

The 3D models, photographs and font were made by other people and keep their own licences. Everyone is named in [CREDITS.md](CREDITS.md) and inside the game under "Credits and sources".
