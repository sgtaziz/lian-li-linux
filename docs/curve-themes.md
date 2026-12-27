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

The daemon runs the import and needs FFmpeg and ffprobe on its path. The
themes come from the `hydroshift-ii-oled-curve` folder of your own L-Connect 3
installation on Windows. No themes are included or downloaded. Use a trusted
source folder and allow space for both the raw video and an MP4.

1. Use the regular user daemon and enable **Use H.264** for the Curve.
2. On the LCD page select **3D theme** for the Curve. Choose **Import 3D
   themes** and select the `hydroshift-ii-oled-curve` folder containing
   `template` and `video`. The daemon must be able to read that folder.
3. Wait for the import summary. The import continues if the GUI closes, and
   reopening the LCD page shows its progress again. An existing theme
   directory is left alone. Templates without a matching video are skipped.
   A failed conversion leaves no selectable partial theme. Stopping the
   daemon cancels the import and keeps the themes it already finished.
4. Select a tile. Some videos have no readout slots. For the others, choose
   a metric and an available sensor for each slot, then save. A missing sensor
   can leave a label and unit on screen without a number.
5. To move a readout, drag it on the preview, or select it and click a new spot.
   You can also enter the horizontal and vertical position of its label. The
   value, unit and bar move with it, and stop at the edges of the screen.
   **Reset position** returns to the theme's own layout, and so does choosing
   another theme. Positions are saved with the LCD settings.

The importer reads layout and bitmap data without instantiating .NET objects.
It restores the first 2 KiB of an obfuscated video, checks the portrait stream
format, creates an MP4 in the panel's native orientation and a landscape
preview, and rotates sprites for the panel. Hidden modules and items are
skipped. The library holds up to 64 themes. Import processes at most 512 MiB
of source video per theme and 2 GiB per batch. Each theme has its own
preparation deadline. Named colors in a bar gradient are unsupported. Bars
that fill vertically are not imported, and rounded corners, background fills
and segmented fills are not drawn.

3D themes always play in their native orientation. 180° mounting is not
supported for this panel.

## Service modes

Each daemon reads `3d-themes` beside its configuration. The GUI shows the
active library path. The GUI offers import when the daemon runs as a user
service, and the daemon accepts an import only from the account it runs as.
To use themes with the system service, import them with the user service
first, then switch. An administrator can also provision complete trusted
theme directories at the displayed path, readable by that daemon. For a
container, the source folder and library must be visible inside it.

Switching between the user and system service copies the themes that the
saved LCD entries use into the new service's library. Themes the destination
already has are kept as they are, and unused themes stay behind. A transfer
carries at most 16 themes, 2048 files and 4 GiB. A theme that is invalid or
over budget is skipped.

Saved entries use the ordinary video type with extra theme settings. Managed
media import copies the MP4 only. If the library lacks the theme, the MP4
plays without its readings. Restore the matching theme directory and retry
failed media to bring the overlay back.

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
