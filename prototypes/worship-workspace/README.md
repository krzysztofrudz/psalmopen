# Worship workspace prototype

From the repository root, serve the prototype locally:

```bash
python3 prototypes/worship-workspace/serve.py
```

Open [localhost:8765](http://127.0.0.1:8765/) in Safari on macOS. The server
compiles the small macOS display helper using `swiftc`; it needs no internet
connection. The prototype uses an independent layout
preference and a temporary meeting queue; it does not use the app's library.

- **Wczytaj próbę** appends two sample songs, an original welcome text, and
  a short public-domain Scripture reading. It leaves audience output alone.
- Pinch over a panel to scale it. Pinch over a gap in the workspace or over
  the workspace zoom label to scale all panels. The slider and panel buttons
  are mouse and keyboard alternatives. Drag the lower-right corner to resize
  and drag the header to reorder. Use the panel menu to reopen hidden panels.
- In the display strip, assign each display **Na żywo**, **Podgląd**, or
  **Bez projekcji**. Leave the operator display off. The test window is
  under **Opcje ekranów**. Use **Odłącz wszystkie ekrany** or Escape in the operator
  window to close native outputs. Disconnecting a target display only
  stops output on that display.
- Drag **Na żywo** or **Podgląd** onto a monitor at the top of the workspace
  for quick routing. Drag an assigned output's **Przenieś** handle to move it
  to another monitor and release the old monitor. **Odłącz** clears the
  assignment. **Pokaż numer** overlays the display number and name for five
  seconds; **Pokaż numery na ekranach** identifies all monitors at once.
- Add a demo song or enter your own text or Scripture excerpt. **▶ Na żywo**
  on the queue row publishes that item; **Pokaż podgląd na żywo** publishes
  the chosen part. **Stop** clears the frame; **Wygaszanie** masks it temporarily.
  The previous and next live buttons step through the queue independently
  of the preview.
- Turn on projection, then resize and reorder the workspace. The audience
  should retain the same frame and dimensions.

Browser verification covered intermediate panel widths with synthetic gesture
events, a narrow viewport, layout restore, and the separate audience window.
Native display routing uses the separate prototype helper. A physical
trackpad and packaged Tauri behavior are outside that verification.
