# HydroShift II OLED Curve 3D themes

The Curve can play a pre-rendered H.264 video and draw live values over it.
Each 3D theme supplies the layout and graphics for those readings. The panel
receives a video stream and separate transparent overlays. At the native
rate the daemon streams the original file. A lower **Max FPS Limit** makes
the daemon prepare a capped copy while preserving the animation speed.
This takes extra time and temporary space. A theme can hide readings for up
to four parts of the loop. The daemon converts those frame ranges to the
prepared video's frame rate so the readings follow the same scenes.

The Curve's hide command takes four pairs of big-endian 32-bit frame
numbers, padded with zeros. The driver marks the last video chunk of each
pass for themes with active ranges and clears the ranges when playback
stops. The converter treats the start and end as inclusive, counting from
zero. It never wraps a range beyond the video into an earlier scene.

## Import

The importer needs FFmpeg and ffprobe on the GUI's path. It reads your own
local L-Connect 3 installation. No themes are included or downloaded.
Use a trusted source folder and allow space for both the raw video and an MP4.

1. Use the regular user daemon and enable **Use H.264** for the Curve.
2. On the LCD page select **3D theme** for the Curve. Choose **Import from
   L-Connect 3** and select the `hydroshift-ii-oled-curve` folder containing
   `template` and `video`.
3. Wait for the import summary. An existing theme directory is left alone.
   Templates without a matching video are skipped. A failed conversion leaves
   no selectable partial theme.
4. Select a tile. Some videos have no readout slots. For the others, choose
   a metric and an available sensor for each slot, then save. A missing sensor
   can leave a label and unit on screen without a number.

The importer reads layout and bitmap data without instantiating .NET objects.
It restores the first 2 KiB of an obfuscated video, checks the portrait stream
format, creates a landscape MP4 and preview, and rotates sprites for the panel.
The library holds up to 64 themes. Import processes at most 512 MiB of source
video per theme and 2 GiB per batch. Each theme has its own preparation
deadline. Named colors in a bar gradient are unsupported.

## Service modes

Each daemon reads `3d-themes` beside its configuration. The GUI shows the
active library path. Direct import is limited to the standard user library.
For a custom or system service, have the administrator provision complete
trusted theme directories at the displayed path, readable by that daemon.
For a container, the files must be visible inside it.

Saved entries use the ordinary video type with extra theme settings. Managed
media transfer copies the MP4 only. If the destination library lacks the
theme, the MP4 can play without its readings. Restore the matching theme
directory and retry failed media to bring the overlay back.

Turning off **Use H.264** stops native playback and prepares the MP4 as
ordinary video frames without overlays. If the MP4 is unavailable or exceeds
the ordinary video limits, the LCD reports a preparation error. The saved
theme selection remains available when you turn H.264 back on.

## Hardware checks

Check a theme with live values and one without them. Watch a loop boundary
and switch to a regular video and a still image. Verify that old values
clear and the pump and fans remain responsive. Repeat after a daemon restart
and suspend and resume. Check the duration with a lower frame limit and
the orientation after turning H.264 off and back on. Value formatting and
digit sizing need confirmation on more hardware.

For a theme with hidden readings, compare the overlay with a visible cue
in the video for at least three loops at native speed and with a lower FPS
limit. Check the first and last hidden frames, then switch to a theme with
no ranges and confirm its readings stay visible.
