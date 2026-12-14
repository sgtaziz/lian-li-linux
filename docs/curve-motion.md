# HydroShift II OLED Curve screen motion

**Motion** appears when the GUI is connected to a daemon with exactly one
HydroShift II OLED Curve LED controller. The screen has no position feedback.
The preview uses the daemon's last estimate and cannot detect an obstruction,
a stall or a screen that was moved by hand.

## Before moving

1. Clear the full range of travel, including space for the cables and tubes.
   Keep your hands clear. The firmware cannot cancel an accepted move.
2. Use **Calibrate** on first use, after a remount, a move outside the daemon,
   a service mode switch, a failed move or any mismatch with the indicated
   position. Calibration drives both axes to their end stops, then raises the
   screen to about 55%. Wait for it to finish.
3. Check the tracked tilt and height against the physical screen before
   confirming any move. The daemon saves its estimate beside its configuration
   after each completed point. An interrupted move can leave the position
   unknown until calibration.

## Plan and run

Set tilt from 0 to 45 degrees and height from 0 to 100%. Add up to 16 points,
each with an optional hold of up to 30 seconds. Previewing or saving a preset
does not move the screen. **Move here** runs one point. **Run once** runs the
path once. The daemon rejects a run if the starting coordinates have changed.

**Cancel remaining** ends a hold or skips later points. A point already in
motion finishes first. Closing the window does not stop a run.

Presets are local to this desktop. In-window shortcuts must be enabled
explicitly for each session. Once enabled they can run a saved path without
another prompt. Disable them before working inside the case.
