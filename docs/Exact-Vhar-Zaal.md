# Exact findings from Vhar’Zaal

Rainharp on an Apple M5 Pro, native wgpu on Metal, high quality. The game moved from Exact `dcc01cf613` to `b83ce64a37` and then `d3f470726c` on 17 December 2026. The engine checkout stayed clean.

## Reproduce the route

Run from the Rainharp directory after sourcing `mac/toolchain.sh`.

```sh
./mac/build.sh
RAINHARP_INPUT=tests/vhar.input ./mac/take.sh
./mac/review.sh vhar
./tests/return.sh vhar
```

The movie and Blender scene use the same poses. The movie has 844 frames at 30 fps. In Blender, check the crest at 169, the stair guards at 369, the blades at 448, Sunburst at 465, the final guard at 528 and the summit at 730. Exact draws the water and spell light. The save test resumes seven times from the passage through the camera turn at the summit.

For the longer approach from Aelthirion, keep the keys held past the usual stop on the ice.

```sh
awk '$1 <= 960' tests/crossing.input > target/through.input
./game inspect --grouped --size 1280x720 --out target/vhar-view --report --json \
  --shot entry:4897:target/through.input --shot water:5230:target/through.input \
  --shot stairs:5310:target/through.input
```

All three frames had zero reported white clipping and no inspection warnings. The interactive camera can still encounter occlusion even when these metrics pass. At the summit, the tree centre fell beyond the end of the camera arm while the surface of the trunk crossed it. Measuring the intersection along the ray before shortening the arm restored the view down the steps.

## What the pin update settled

The same 430 frames of the ford replay decoded to identical frame checksums on both pins, and the 48 kHz stereo samples matched byte for byte. The comparison preceded the foliage and camera adjustments. To repeat it, run this once on each verified build with the same art, keeping the two outputs separate.

```sh
pin=$(git -C engine rev-parse HEAD)
cargo build --locked --release --example walk --target-dir "target/$pin"
RAINHARP_VHAR=1 RAINHARP_INPUT=tests/vhar-ford.input \
  "target/$pin/release/examples/walk" 960 540 430 | \
  ffmpeg -loglevel error -f rawvideo -pix_fmt rgba -s 960x540 -r 30 -i - \
  -pix_fmt yuv420p -c:v h264_videotoolbox -b:v 6M "target/$pin.mp4"
ffmpeg -v error -i "target/$pin.mp4" -f framemd5 "target/$pin.md5"
cp target/walk.f32 "target/$pin.f32"
```

Exact now prints drawable size in a native timing run. With `RAINHARP_VHAR=1 target/Rainharp.app/Contents/MacOS/Rainharp --seconds 12 --size 960x540`, the drawable was 1920×1080. The pass recorded 643 frames, a median of 1.000 display periods from turn start to present returning, and a 95th percentile of 1.029 periods. The first frame arrived after 1.40 seconds. This measured the stationary start at the cleft. The movie includes readback and encoding and cannot establish live combat frame rate.

## Candidates for Exact

1. **Ship a test for matching weapon contact to a rendered socket.** Run `./game test the_blade_reaches`. The simulation uses a pair of baked points per attack key. The test finds the hand on the correct model through the catalogue digest, resolves the actor by its placement, and calls `AnimationState::node` at phase one. It compares both points with a 2 mm tolerance. The same-named hand can belong to several visible actors. Exact’s new `game/guide/SPATIAL.md` example on `d3f470726c` covers the model and baked node lookup. The ford replay checks the weapon through the held damage frame and both boots through the traveller’s recoil. Keep the simulation independent of the renderer.
2. **Give post effects a shared camera-ray example.** Compare the opening of `effect` in `src/river.wgsl`, `pool.wgsl`, `wake.wgsl` and `magic.wgsl`. Steam uses distance along a unit ray. Pool depth uses distance along the unnormalised view ray. A documented helper returning eye, ray and depth in consistent units would remove the repeated matrix reconstruction. Check a shallow pool at both screen edges with the camera pitched up and down and include a sky pixel.
3. **Document a bounded queue of overlapping impacts.** Exact's post interface in `game/post/src/lib.rs` has eight vector slots. The lake uses two for its bounds, water level and clock and six for impacts. At ticks 894–931 three guards and a spell compete with footsteps. The follow-up below uses stepped slots. A worked example could also cover contact priorities when all slots are occupied.
4. **Support replaying a held script at live cadence for timing.** The native host accepts a script with `--held` and rejects `--seconds` in that mode. The game currently has separate paths for deterministic captures and live timing. A timed input feeder that reports tick debt, drawable sizes and frame intervals would let the same court encounter serve both checks. Compare the final simulation hash to the held run when no inputs were dropped.

One optimisation belongs in the art. The canopy already casts the shadow. Replacing twelve-triangle leaf tips with two-triangle silhouettes and removing their duplicate shadow draws preserved the outline. The 430-frame capture with encoding took 11.50 seconds before and 9.96 seconds after the pass, which also changed the steam and lighting. These single runs do not isolate GPU cost.

## Follow-up from the gameplay review

| Earlier courtyard | Revised courtyard |
| --- | --- |
| ![Slabs and lamps in the flooded court](vhar-court-before.jpg) | ![Carved stair, serpent heads and reeds seen from the same approach](vhar-court.jpg) |

The two images show the same point in the ride. The new camera keeps the guards in view during combat. The replay now turns toward the group over eight ticks before the second cast.

On `b83ce64a37`, the revised pass took 3.34 seconds to reach the first frame and 1.06 seconds on a repeat launch. Both runs had a median of 0.999 display periods at 1920×1080. The respective 95th percentiles were 1.036 and 1.031. The timed window stayed in the pass. The combat movie measures a separate capture path.

**Weight wind from the attachment point.** Run `./game test basin_wind`. The built-in wind displacement grows with local height to the power of 1.5. The first mesh passed world-space vertices straight through an identity pose. A wall vine 60 metres above the origin received the weight of a 60-metre plant and visibly detached from the stone. The basin now keeps the baked forest rigid and gives each patch of rushes its own origin at the stems. A mesh inspection warning could report peak displacement compared with the height of the bounds. A per-vertex bend weight would also let a single batch hold plants at different elevations.

**Step a recycled impact slot.** Run `./game test replacing_a_ripple`. In the earlier version, replacing one guard’s splash with another’s let a blended parameter move the centre between them for a frame. The six records use `ParameterKind::Step` now. The level and time still blend. A small example contrasting a persistent emitter with a reused slot would help in the post-effect guide.

**Report headroom in deterministic captures.** Run `RAINHARP_INPUT=tests/vhar.input ./mac/take.sh` and inspect the stereo floats in `target/walk.f32` before AAC encoding. Replaying a mix bit for bit can still reproduce clipping bit for bit. Capture diagnostics could include peak, count of samples at full scale, loudest second and active sound names at that point. The first recording had 257 channel samples above an absolute value of 0.999. The strongest overlap came during the courtyard encounter. Rainharp now distinguishes near and distant strides, suppresses simultaneous lower-priority splashes, and reserves room for the spell and shield. With the revised footsteps and blade sounds, the courtyard route peaked at 0.6397 and the ford encounter at 0.4316. Both had zero samples over 0.999.

## Feet and weapon contacts

Run `RAINHARP_INPUT=tests/vhar-ford.input ./mac/take.sh` for the approach on foot at 60 fps. Watch the rising cut at 10.6 seconds and the downward cut meeting the Veil at 11.55 seconds. The animation tracks in the companion TSV files use 30 fps. The first blade stops at key 27 on impact. The second holds key 25 as the shield deflects it.

Two additions to Exact’s inspection tools would help here.

- Show the active foot contact, the selected material and the playing sound in the same frame. The old pass played the stone sample anywhere above 51 metres, including the dirt trail. `./game test basin_footsteps` checks the same points with boots and hooves.
- Draw a socket’s path between ticks over a gameplay frame, with markers where playback pauses. The tip travels about 60 cm in a single tick near the centre of a cut. Rainharp samples four intervals along that motion and checks the edge from the collar to the tip. `./game test guards_cut` covers both cuts, three lengths, dodges, blocks and misses.

**Show which clip drives each joint.** Run `./game test drawing_and_casting` to interrupt a moving draw. The stride and the spell advance on separate clocks. The braid used to follow the stride while its parent followed the spell. Both clips looked plausible alone. A joint inspector showing the contributing clips and their sample times along the parent chain would have exposed the mismatch. Rainharp now samples the blended pose with `AnimationState::node` and checks the braid against the collar, the cape panel and the blade segment.

## Verify the next Exact revision

Moving the revised region from `b83ce64a37` to `d3f470726c` preserved all 1,350,400 stereo sample frames byte for byte. Of 844 decoded H.264 frames, 843 matched exactly. At zero-based frame 152 the mean absolute RGB difference was 0.113 on a 0–255 scale. Direct, uncompressed 1920×1080 captures at the corresponding tick 306 and at tick 738 matched pixel for pixel. Compare raw captures before attributing an encoded difference to the renderer.

The new revision reached the first frame in 1.24 seconds on a repeat 12-second launch at the pass. Median time to present was 0.999 display periods and the 95th percentile was 1.059 at 60 Hz. These are stationary measurements. Use the live replay proposal above for combat timing.
