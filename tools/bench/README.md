# OpenViacam test bench (step B0)

## What it is

The bench measures a head tracker with numbers. It uses videos where the
correct face position is known for each frame. It runs the ORIGINAL tracker
(`CVisionPipeline` in `src/visionpipeline.cpp`, unchanged) on these videos.
The result is a set of reference numbers. A new tracker (plan step B2) must
do better on the same videos.

There are two programs:

| Program | Job |
|---|---|
| `ov-synthvideo` | Makes a test video (`.avi`) and its truth file (`.truth.csv`). |
| `ov-replay` | Runs the original tracker on a video. Writes the tracker output. With `--truth`, it prints metrics. |

## How to run

1. Build with the tools switched on (Developer PowerShell for Visual Studio):

   ```
   cmake --preset windows-x64-release -DOV_BUILD_TOOLS=ON
   cmake --build --preset windows-x64-release
   ```

2. Run the bench:

   ```
   powershell -File tools\bench\run-bench.ps1
   ```

   The script makes the videos in `out\bench\`, runs `ov-replay` two times on
   each, checks that the two outputs are identical, and prints a table.
   Nothing in `out\` is tracked by git.

The face image is `data\face.jpg`. Its source and licence are in
`data\SOURCE.md`.

## The scenarios

Each video is 10 s, 640 x 480, 30 frames per second (300 frames), MJPG.
The face photo moves over a grey, lightly textured background. A small amount
of seeded camera noise is added to each frame (`--noise`, default 2 grey
levels; `--noise 0` switches it off). All random values use fixed seeds and
the program does not use a clock: the same input gives the same video.

| Name | What the face does | What it models |
|---|---|---|
| `still` | Does not move. | A user who keeps the head still. Shows noise and drift at rest. |
| `slow-pan` | One slow sweep: 100 px on x (0.1 Hz) and 40 px on y (0.15 Hz). | Slow intended head movement. |
| `circle` | Circle, 70 px radius, 0.25 Hz (up to about 3.7 px per frame). | Faster, continuous movement. |
| `tremor` | Around one point: sine waves of 4 to 6 Hz (1 to 2 px), a small roll of 0.5 degree, and seeded noise. | Involuntary movement. |
| `jerks` | Seeded sudden steps of 15 to 40 px in 4 frames, each 25 to 45 frames. | Sudden movements (spasm, startle). |
| `pan-tremor` | The `slow-pan` path plus the `tremor` movement. | Intended and involuntary movement together. |

**The synthetic tremor is only a model of involuntary movement.** It is a
sum of sine waves and noise. Real tremor is not like this. Real videos of
real people are still needed. The maintainer can add them later.

## The tracker output

`ov-replay` writes a CSV file: `frame, vx, vy, face_found`.

- `vx`, `vy`: the velocity that `ProcessImage` returns for the frame. The
  original code computes `2 * (average motion of the tracked points, in
  pixels per frame)`. The sign of `vx` is such that, with the mirrored image
  of the real program, a face that moves right in the video gives a positive
  `vx`. A face that moves down gives a positive `vy`.
- `face_found`: 1 when the face detector found a face in the last 5 s of
  video time.

### How the replay feeds the tracker

- Each frame is a BGR `cv::Mat`, mirrored left to right, as the camera code
  of `eviacam.exe` does (`SetHorizontalFlip(true)`). Use `--no-flip` to
  switch it off.
- The tracker has a face detection thread that uses the wall clock. This
  would make the output change from run to run. The replay holds the thread
  still and runs the same detection function from the main thread at fixed
  frame numbers (frame 1, then every 12 frames = 400 ms, as the original
  thread period). This is the one difference from the real program.
  See the comment at the top of `replay.cpp`.

## The metrics

`ov-replay VIDEO --out OUT.csv --truth TRUTH.csv` prints these numbers.
Pixel values are in video pixels. The tracker output is divided by 2 (the
fixed gain of the original code) to give pixels per frame, so that it can be
compared with the truth.

| Name | Meaning | Good value |
|---|---|---|
| `face_found_pct` | Percent of frames with `face_found` = 1. | High |
| `jitter_still_px` | Standard deviation of the tracker output on frames where the truth does not move (both axes together). `NA` if the truth always moves. | Low |
| `residual_px` | Standard deviation of (tracker velocity minus true velocity) over all frames. Includes jitter, lag and gain error. | Low |
| `drift_px` | Distance between (sum of the tracker output) and (true net displacement), from the first to the last frame. | Low |
| `corr` | Pearson correlation of tracker velocity and true velocity (x and y together). `NA` if the truth does not move. | Near 1 |
| `gain` | Least-squares gain from true velocity to tracker velocity, after the division by 2. 1.0 means the tracker output is exactly 2 times the true motion, as the code says. | Near 1 |
| `lag_frames` | Shift (-5 to +5 frames) with the best correlation. A positive value means the tracker is late. For the periodic `tremor` the lag can be wrong by one period. | 0 |

True velocity at frame `i` is the truth position at `i` minus the position at
`i - 1`. The truth position is the centre of the face photo.

## Limits

- The motion is a rigid movement of one photo over a static background.
  There is no depth, no rotation of the head in 3-D, no change of light, no
  blink or mouth movement. This is easy for a tracker based on optical flow.
  Good numbers here do not prove good behaviour with real people.
- The synthetic tremor is only a model (see above).
- Only one face (a NASA portrait), with a small amount of camera noise.
- `jerks`: the original tracker uses a small search window with no image
  pyramid, so it can lose the points after a step. The face detector then
  sets the area again after about 400 ms. The numbers show this.
- The replay does not use the real camera, the real time of the frames, the
  pointer code or the motion calibration. It measures only the tracker.
- The video is decoded with the Windows media library, because the OpenCV of
  this build has no JPEG decoder of its own. Two runs on the same machine
  are identical. Other machines can differ by very small amounts.
- All numbers are "built and run, not tested with a real webcam".
