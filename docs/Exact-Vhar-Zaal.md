# Exact findings from Vhar’Zaal

Rainharp on an Apple M5 Pro, native wgpu on Metal, high quality. The game moved from Exact `dcc01cf613` to `b83ce64a37` on 17 December 2026. The engine checkout stayed clean.

## Reproduce the route

Run from the Rainharp directory after sourcing `mac/toolchain.sh`.

```sh
./mac/build.sh
RAINHARP_INPUT=tests/vhar.input ./mac/take.sh
./mac/review.sh vhar
./tests/return.sh vhar
```

The movie and Blender scene use the same poses. The movie has 844 frames at 30 fps. In Blender, check the crest at 169, the stair guards at 369, the spears at 448, Sunburst at 465, the final guard at 528 and the summit at 730. Exact draws the water and spell light. The save test resumes seven times from the passage through the camera turn at the summit.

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

1. **Ship a test for matching weapon contact to a rendered socket.** Run `./game test the_spear_reaches`. The simulation uses a pair of baked points per attack key. The test finds the hand on the correct model through the catalogue digest, resolves the actor by its placement, and calls `AnimationState::node` at phase one. It compares both points with a 2 mm tolerance. The same-named hand can belong to several visible actors. A guide example resolving a joint by model and actor, then checking a blended motion and a held hit, would make this reusable. Keep the simulation independent of the renderer.
2. **Give post effects a shared camera-ray example.** Compare the opening of `effect` in `src/river.wgsl`, `pool.wgsl`, `wake.wgsl` and `magic.wgsl`. Steam uses distance along a unit ray. Pool depth uses distance along the unnormalised view ray. A documented helper returning eye, ray and depth in consistent units would remove the repeated matrix reconstruction. Check a shallow pool at both screen edges with the camera pitched up and down and include a sky pixel.
3. **Document a bounded queue of overlapping impacts.** Exact's post interface in `game/post/src/lib.rs` has eight vector slots. The lake uses two for its bounds, water level and clock and six for impacts. At ticks 894–931 three guards and a spell compete with footsteps. A worked example that retains new contacts, expires old ones and avoids interpolating a reused slot across the lake would help. Measure the cost before increasing the slot limit.
4. **Support replaying a held script at live cadence for timing.** The native host accepts a script with `--held` and rejects `--seconds` in that mode. The game currently has separate paths for deterministic captures and live timing. A timed input feeder that reports tick debt, drawable sizes and frame intervals would let the same court encounter serve both checks. Compare the final simulation hash to the held run when no inputs were dropped.

One optimisation belongs in the art. The canopy already casts the shadow. Replacing twelve-triangle leaf tips with two-triangle silhouettes and removing their duplicate shadow draws preserved the outline. The 430-frame capture with encoding took 11.50 seconds before and 9.96 seconds after the pass, which also changed the steam and lighting. These single runs do not isolate GPU cost.
