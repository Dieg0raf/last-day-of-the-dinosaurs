# The impact: every number, where it comes from, and where the game bends it

The formulas are in `rust/src/impact.rs`, one function for each. The tests in `rust/src/tests.rs` check them against the worked examples printed in the paper.

"Collins" is Collins, Melosh and Marcus 2005, the paper behind the Earth Impact Effects Program: https://articles.adsabs.harvard.edu/pdf/2005M%26PS...40..817C . The numbers in brackets are its equation numbers.

## What goes in

| Input | Value | Source |
|---|---|---|
| Width of the asteroid | 12 km | Collins et al. 2020, https://www.nature.com/articles/s41467-020-15269-x . Morgan et al. 2022 gives 12.2 to 14.4 km for a hit at 18 km/s and 45 to 60 degrees, https://par.nsf.gov/servlets/purl/10349743 |
| Its density | 2,630 kg/m³ | Collins et al. 2020 |
| Speed | 20 km/s | Collins et al. 2020 |
| Angle | 60° above the ground, from the north-east | Collins et al. 2020: 45 to 60°, from the north-east |
| Distance to the valley | 475 km | Chosen for the game |

## What comes out

| Quantity | Formula | Result | Check against other work |
|---|---|---|---|
| Energy | (1) E = π/12 · ρ · L³ · v² | 4.76 × 10²³ J, or 114 million megatons | Morgan et al. 2022: about 10²³ J. The tsunami study: 3 × 10²³ J |
| Hole at its widest | (21) 1.161 (ρ/ρ_rock)^⅓ L^0.78 v^0.44 g^−0.22 sin^⅓θ | 78 km wide | Gulick et al. 2019: a hole 40 to 50 km in radius "within tens of seconds", https://pmc.ncbi.nlm.nih.gov/articles/PMC6765282/ |
| Its depth | (25) width / 2√2 | 28 km | The tsunami study also starts from 28 km |
| Final crater | (22, 27) 1.17 D^1.13 / 3.2^0.13 | 139 km by formula | Measured: about 180 to 200 km. **The game says 180**, the measured value |
| Fireball, radius | (32) 0.002 E^⅓ | 156 km | |
| Time to grow to that size | (33) radius / v | 7.8 s | |
| Hidden by the curve of the Earth | (37) (1 − cos Δ) R | The lowest 17.7 km | |
| Share you can see | (36) | 86% | |
| Heat on the valley at its peak | σT⁴ (radius / distance)² × share seen, T = 3,000 K; this is (34) divided by (35) | 425 kW/m², about 400 times full sunshine | |
| How long it shines | (35) η E / (2π R_f² σT⁴) | 67 s with η = 0.0001; 34 minutes with η = 0.003 | The paper uses 0.003 and gives a range of 0.0001 to 0.01 |
| Total heat | (34) × (36) | 29 MJ/m² with η = 0.0001; 862 with 0.003 | |
| Heat that sets things alight | (39) 1 Mt value × (E / 1 Mt)^⅙ | Trees 5.5, grass 8.4, third-degree burns 9.2, clothing 22 MJ/m² | One megaton values, table 1: trees 0.25, grass 0.38, clothing 1.0 |
| Earthquake | (40) M = 0.67 log₁₀E − 5.87 | 9.99 | |
| As felt in the valley | (41b) M − 0.0048 r − 1.1644 | Like a magnitude 6.5 under your feet | |
| Ground wave arrives | (42) distance / 5 km/s | 95 s | DePalma et al. 2019: 10 to 13 minutes at Tanis, 3,050 km away, https://pmc.ncbi.nlm.nih.gov/articles/PMC6486721/ |
| Speed of the thrown rock | (52), 45° | 2.12 km/s | |
| Thrown rock arrives | (49 to 51) | 325 s | |
| Depth of the blanket it leaves | (47) D⁴ / 112 r³ | About 3 m | |
| Air blast, pressure | (54, 57) | 7.4 bar by formula. The paper says that is 2 to 5 times too high for blows this large, so 1.5 to 3.7 bar | |
| Wind behind it | (59) | 230 to 425 m/s. 62 m/s is enough to flatten 90% of trees (table 4) | |
| Air blast arrives | (64) distance / 330 m/s | 24 minutes | The paper's own shock-speed law (62, 63) gives 4 to 9 minutes. The game keeps 24, which is also what the online program says |
| Sea wave | Range et al. 2022, https://physicstoday.aip.org/quick-study/the-tsunami-triggered-by-the-chicxulub-impact | 4.5 km high after 2½ minutes; 1.5 km high and 220 km out after 10 minutes; then about 200 m/s | It does not reach the valley while you play |
| Glow of the falling rock | Up to about 6 kW/m² at the ground (Goldin and Melosh 2009); dust can make it 3.5 times stronger | Red sky, dry grass can burn | https://news.agu.org/press-release/chicxulub-impact-dust-set-the-dinosaurs-world-on-fire/ |

## The cloud: how it grows, and what it looks like (`js/blast.js`)

One set of laws draws both the film and the sky over the valley, so they always agree.

| What | How it is worked out | Result | Source |
|---|---|---|---|
| Speed of rock thrown out x km from the middle | v = C₁ [H₁ (4π/3)^⅓]^−(2+μ)/2μ · √(gR) · (x/R)^−1/μ · (1 − x/n₂R)^p, thrown at 45°, with the values for sand: μ 0.41, C₁ 0.55, H₁ 0.59, n₂ 1.3, p 0.3. R is 39 km, half the hole at its widest | 10 km/s from 10 km out, 2.1 km/s from 19 km, 0.6 km/s from 30 km | Housen and Holsapple 2011; the law and its values as printed in https://arxiv.org/abs/2205.06607 (equation 1, table B1) |
| When it leaves | When the edge of the growing hole gets there. The hole opens as time to the power 0.29 and is full size after 45 s | The fastest rock leaves in the first second | The same law; Collins et al. 2020 has the hole dug inside the first minute |
| Shape of the curtain | Every piece only falls after that, on a round Earth. Join them up and you have the curtain | Its foot is 58 km out after 95 s and 200 km after 200 s. It reaches the valley at about 320 s | Checked against Collins' own 325 s |
| Hot gas and vapour inside it | Shoots out at up to about 9 km/s and keeps its speed, boxed in by the curtain. It leans to the south-west, away from where the asteroid came from | Hundreds of kilometres high within a minute | Morgan et al. 2022: a plume of several thousand kelvin, "bounded by" the cone of thrown rock, that climbs hundreds of km. 80 to 90% of the thrown mass is in the curtain |
| Ball of fire | (32, 33) | 156 km from middle to edge at 7.8 s, and 3,000 K. Until then you cannot see into it; after that it clears | Collins. The mottled skin, the dark rim and the clearing follow films of bomb tests and Brode's fireball theory |
| Colour of anything that glows | Planck's law, turned into the red, green and blue of a screen | 3,000 K is orange, 6,500 K white, above that blue-white | Within a few percent of the full sum over all wavelengths, 1,500 to 10,000 K |
| Blast in the air over the sea | (54, 57, 62) with half the pressure, the paper's own correction | 131 km out after 24 s | Collins |
| Colour of the thrown rock | Pale brown and grey: the top 3 km here was limestone and salts, with granite under it | | Morgan et al. 2022 for the rock. The exact shade is ours |

Pebbles and beads falling back glow 50 to 70 km up, all on slanted paths from the north. At 2.1 km/s and that far away they creep across the sky at about one degree a second, and each lasts a few seconds. (Before, they were long lines that shot out from one point. That was wrong: rock this slow does not streak like a shooting star.) How many you see and how bright each one is are ours.

**Ours, not from a paper:** how fast the outer skin of the cloud darkens after 7.8 s, the ring of steam where the curtain falls into the sea, the folds in the curtain, and the brightness. A real camera could not show the fire and the daylit Earth in one picture; the film squeezes that range.

## The river

| What | How it is worked out | Source |
|---|---|---|
| How fast ripples run | Speed² = g L / 2π, plus surface tension for the smallest. 1.7 m waves run at 1.6 m/s, 12 cm ones at 0.45 m/s. Before, all of them crept at 0.2 m/s or less, which is why the water looked thick | The standard law for waves in deep water |
| The river rocks from bank to bank after the ground wave | One swing takes 2 × width / √(g × depth): 22 s for 60 m and 3 m | The standard law for water rocking in a basin. DePalma et al. 2019 found the marks of exactly this at Tanis. The height here, up to half a metre, is ours |

## Rocks falling on the valley

The code is in `rust/src/rocks.rs`. The fall is worked out in steps when the game starts: m dv/dt = −½ ρ C A v² + m g.

| What goes in | Value | Source |
|---|---|---|
| Speed at the start | 2.12 km/s, 45°, less what the climb to 80 km costs | (52) in Collins |
| The air | 1.225 kg/m³ at the ground, thinning with height; 10,330 kg over each square metre | Standard values |
| Drag number C | 1 | Our choice for a rough, tumbling lump. NASA measured 1.28 for a flat plate and 0.07 to 0.5 for a ball, https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/shape-effects-on-drag/ |
| Rock | 2,600 kg/m³ | |

| Rock | Lands at | Slant from straight down | Crater radius |
|---|---|---|---|
| 5 cm | 37 m/s | 0° | 0.1 m |
| 0.3 m | 94 m/s | 0° | 0.9 m |
| 0.7 m | 150 m/s | 4° | 2.0 m |
| 1 m | 188 m/s | 12° | 2.9 m |
| 1.5 m | 274 m/s | 26° | 4.5 m |
| 2 m | 375 m/s | 33° | 6.2 m |
| 3.5 m | 706 m/s | 40° | 11.8 m |
| 5.6 m | 1,040 m/s | 43° | 19.7 m |

| Quantity | Formula | Source, or our own guess |
|---|---|---|
| Steady falling speed of the small ones | √(2W / C ρ A) | https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/termvel/ . Rocks under half a metre land within 5% of it |
| Crater | V = 0.132 (m/ρ) π₂^−0.51, radius 1.4 V^⅓, dry sand, downward speed only | Holsapple, https://www.lpi.usra.edu/lunar/tools/lunarcratercalc/theory.pdf . It warns that tests are few below 1 km/s, so these are rough. Firmer soil would give smaller holes |
| Speed of the soil | Grows with √(g × crater radius), most of it slow, at 45 to 60° | Usual scaling, but we opened no source for it. The shape of the fingers and the dust is drawn by eye |
| Heat of the skin | 3 mm of rock warmed by the air in front of it | Our own estimate. Only the 4 to 6 metre ones come in with a dull red face, about 700 to 850 K |
| Air blast | Pressure curve of Kinney and Graham. The share of the energy in it grows from nothing at 340 m/s to all of it at 1,000 | We did not open the book, and the share is our guess. Rocks under about 1.8 m make no blast at all |
| Sound | Distance / 340 m/s | Rocks over about 1.8 m land faster than sound, so you hear them after they hit |

**How big were the real ones?** Boulders 3 to 8 m across lie in the thrown-out rock at Albion Island in Belize: https://ntrs.nasa.gov/citations/20000031475 . The authors think that layer was a flow along the ground, partly fed by falling rock. So it shows that boulders got that far, but not that they dropped out of the sky one by one.

## What was wrong before

1. **Thrown rock came at 309 s.** That used a home-made correction for the curve of the Earth. The paper's equations give 325 s.
2. **The heat ignored the horizon.** 14% of the fireball is below it. The peak is 425 kW/m², not 496.
3. **The curtain of thrown rock was a thin shell sweeping overhead.** All rock thrown at 45 degrees lies on one widening cone, open at the top. The foot of that cone now reaches the valley at the arrival time.
4. **Falling rocks landed at 2,150 m/s, with a white flash.** That is their speed at the top of the air. The air slows them, so a one-metre rock lands at 188 m/s. At that speed nothing glows or turns to vapour. A hit is now soil, stones and dust.
5. **The game moved rocks away from you.** It no longer does. They land where the fall takes them.

## Where the game bends the truth

| What you see | What is real | Why |
|---|---|---|
| The heat lasts about a minute | With the paper's usual light share, half an hour | You could never leave the shade. The game takes the low end of the paper's range, and then cools it faster still: about 12 MJ/m² in all, not 29 |
| The heat kills you after about 2½ seconds in full light | Bare skin would burn in well under a second | 1 MJ/m² is what sets clothes alight in the paper's table. Two millimetres of steel armour warms by about 28 degrees a second at this heat (our own estimate), so the armour buys those seconds |
| The ground wave crosses the last few hundred metres at 170 m/s | 5,000 m/s: it would cross the valley in a third of a second | So you can see it come. It still arrives at 95 s |
| The ground rolls about a metre, with a wall of dust | Published work does not give a height for this place | Drawn by eye |
| In the film, the ground wave is a ridge hundreds of metres high under a line of dust a kilometre high | Metres at most | You could not see it from the air. The film says "the wave far taller" |
| Parts of the film run fast | | The film says so, with the number: 2 to 9 times faster than real over the crater, 6 times along the way |
| The air blast in the last film is slow | 330 m/s | The film says "a third of its real speed" |
| Smoke stands on every horizon within two minutes | The heat that arrives is well above what sets trees and grass alight (see the table above), so fires all round fit the paper. How fast the smoke climbs and how thick it looks is our own guess | No source we found gives it for this distance |
| The fireball is yellow, then orange, then red | Colours follow Planck's law from the paper's 3,000 K, cooling. Brightness is squeezed so a screen can show it | A screen cannot show the real range |
| Stones fall in the valley from 228 s, before the main arrival at 325 s | Rock thrown lower and faster comes first | The mean piece here would be about 1.5 cm. That is the steady patter of gravel. The boulders are real sizes, but far too many of them |
| About a third of the volleys are aimed at where you are heading | Nobody aimed them | So that standing still or running blindly is not safe. Each one can be seen for at least two seconds, and there is always a way out |
| The dust behind a rock high overhead looks pale | It would be hard to see against a black sky | So you can see it coming |
| Folds and a ragged edge on the curtain | The laws give one smooth curtain | Drawn after photographs of large explosions |

## Sources that could not be opened

The full Range et al. 2022 paper (the authors' own summary in Physics Today was used), Robertson et al. 2013, and Goldin and Melosh 2009 (only search summaries were seen, so treat the 6 kW/m² as second-hand). One oddity: table 6 in Collins prints 77 bar for the 18 km asteroid, but the printed equation gives 131. The other worked examples match.
