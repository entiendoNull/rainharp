# Rainharp audio credits

Rainharp adapts the local 24 kHz recordings credited in Rimewatch’s `art/AUDIO.md`. The source files stay in that checkout. Run `python3 art/foley.py` with NumPy and SciPy to rebuild the mono contact bank.

## Hooves

[Horse Gallop on Different Surfaces](https://opengameart.org/content/horse-gallop-on-different-surfaces) by congusbongus is licensed under [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/). Rimewatch cut, filtered and levelled individual contacts. Rainharp retimes them, filters them for distance and footing, layers original surface sounds and varies the pitch and level in play.

The collection credits three original recordings under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

- [Single Horse Galopp](https://freesound.org/people/D4XX/sounds/564628/) by D4XX
- [SRS Foley Horse Galloping](https://freesound.org/people/StephenSaldanha/sounds/165532/) by StephenSaldanha
- [SFX Horse Trot](https://freesound.org/people/MrFizzywig/sounds/581834/) by MrFizzywig

## Footsteps, clothing and combat

[50 RPG Sound Effects](https://opengameart.org/content/50-rpg-sound-effects) by Kenney and [RPG Sound Pack](https://opengameart.org/content/rpg-sound-pack) by artisticdude are released under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Rainharp uses filtered and layered excerpts from Rimewatch’s footstep, cloth, leather, swing and contact edits.

## Spells and music

Rainharp layers procedural cues from the local Exact RPG demo with original spray, low-frequency impacts and early reflections. The four exploration parts are synthesized in `src/score.rs`. The percussion uses the local Exact RPG demo’s floor, hide and rim synthesis with a new eight-bar rhythm at 108 bpm. Run `python3 art/drums.py` with NumPy and SciPy to rebuild the 48 kHz stereo loop.

## The Sunken Kingdom of Vhar’Zaal

The reed and bronze-key theme and the battle drums are original synthesis in `src/score.rs`. Both tracks loop over eight bars of six beats. The marsh calls, hiss, gong and spear sound come from `src/sound.rs`. Water contacts reuse the existing hoof and boot recordings.
