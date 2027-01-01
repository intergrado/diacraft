---
id: zoom-and-pan
title: Zoom and move around the page
summary: Zoom with the wheel, the keys, the status bar, the Zoom dialog or the magnifier, fit the page, and scroll it with the bars, the keys or a drag.
keywords: zoom, zoom in, zoom out, magnify, magnifier, fit, fit to window, page width, percentage, pan, scroll, scroll bar, scroll lock, arrow keys, wheel, mouse wheel, touchpad, slider, pinch, autoscroll
site: no
---
The drawing can be zoomed from 1% up to a top that depends on the page and the screen. The top is at least 1,000%, and more on a small page.

On a Letter page the top is about 2,479% on a screen at 125% scaling and 3,098% at 100%. At 100% a paper inch is shown its real size on a screen of the system's usual density.

## Zoom with the wheel or a pinch {#wheel}

Hold Ctrl (Command on a Mac) and turn the wheel over the drawing: forward zooms in and back zooms out.

Each notch goes to the next zoom of a fixed list, and the point under the pointer stays where it is. The list runs from 1% through 10%, 25%, 50%, 75%, 100%, 133%, 167%, 200%, 400% and 1,000% up to 3,000%.

From a zoom between two of them, a notch goes to the next one that way. A step that would pass the page's top stops on it.

On a trackpad, a pinch zooms smoothly about the pointer. The wheel without Ctrl scrolls the page, and with Shift it scrolls across. A drag with the middle button moves the page. See also [Scroll the page](#scroll). On a touch screen, fingers move and zoom the page: see [Use a touch screen](topic:touch-screens).

To zoom without Ctrl, turn on **Zoom with the mouse wheel** in File, Options, [Advanced](topic:options#advanced). The wheel then does this:

- Alone or with Shift, it zooms about the pointer.
- With Ctrl (Command on a Mac), it scrolls up and down.
- With Ctrl and Shift, it scrolls across.

Two fingers on a trackpad still scroll, unless your system reports them as a mouse wheel.

## Scroll the page {#scroll}

A drawing window has a scroll bar at the right of the drawing area and one below it, in the row of the page tabs.

- Drag the thumb, the block on the bar, to move the view.
- Press an arrow at an end to move the view a little. Press the bar beside the thumb to move it by one view. A press that you hold goes on.
- The bars reach past the page by a page's width at each side and three quarters of its height above and below.

The keys scroll as well:

- With nothing selected, [Up](key:Up), [Down](key:Down), [Left](key:Left) and [Right](key:Right) move the view a little, also with Shift.
- [Page Up](key:PageUp) and [Page Down](key:PageDown) move it by three quarters of a view up or down.
- [Home](key:Home) shows the upper left of the page, and [End](key:End) its lower left.

The last four also work with shapes selected, and the shapes stay where they are. The arrow keys then move the shapes.

While Scroll Lock is on, the arrow keys scroll too with shapes selected, and the shapes stay. The Scroll Lock key turns it on and off. A Mac has no such key, and some Linux desktops ignore it.

## Scroll while you drag {#drag-scroll}

Hold a shape, a handle, a line you draw or a shape from the Shapes window just inside an edge of the drawing area. After a moment the view scrolls toward that edge, and what you drag stays under the pointer.

Move the pointer away from the edge to stop. A drag that starts at the edge scrolls only after you have moved away from it once. Letting go keeps the view where it is. [Esc](key:Escape) ends the drag and puts the view back.

## Zoom with the keys {#keys}

[Zoom In](cmd:view.zoomIn), [Alt+F6](key:Alt+F6) or [Ctrl+=](key:Cmd+=), goes to the next zoom of the list that is at least a quarter larger. While you type in a shape, [Ctrl+=](key:Cmd+=) is Subscript instead. [Zoom Out](cmd:view.zoomOut), [Alt+Shift+F6](key:Alt+Shift+F6) or [Ctrl+-](key:Cmd+-), goes to the next one at least a fifth smaller. The middle of the drawing area stays where it is.

These keys zoom the drawing only, never the ribbon, panes or dialogs. While a dialog, the File view or a shape's text is open, Ctrl with Plus or Minus (Command on a Mac) does nothing.

## Zoom with the status bar {#status-bar}

- The slider runs from 10% at its left end to 400% at its right end, with 100% in its middle. Press or drag on it to set the zoom.
- The plus and minus buttons beside it step the zoom between 10% and 400%, and always stop at 100% on the way.
- The percentage beside the slider opens the Zoom dialog.

## Choose a zoom in the Zoom dialog {#dialog}

1. Choose [Zoom](ctl:ZoomDialog) on the View tab, or the percentage in the status bar. The dialog opens on the zoom the drawing has now.
2. Choose 400%, 200%, 150%, 100% (Actual size), 75% or 50%, Page width or Whole page, or choose Percentage and type a whole number from 1 to the page's top.
3. Choose OK.

A number the box does not take is refused, and the dialog says so and stays open. Cancel changes nothing.

## Use the magnifier {#magnifier}

Hold Ctrl and Shift (Command and Shift on a Mac) over the drawing: the pointer is a magnifier.

- A click zooms in to the next zoom of the wheel's list, about the point clicked. A right click zooms out.
- A drag zooms to the rectangle dragged, and its middle comes to the middle of the drawing area.
- A drag with the right button moves the page.
- Press Escape or switch pages to cancel a drag. Release the button before starting another gesture.

The magnifier never selects a shape, and its right click opens no menu.

## Fit the page {#fit}

- [Fit to Window](ctl:ZoomFitToWindow) shows the whole page in the drawing area, centered, with a little room round it. Its keys are [Ctrl+Shift+W](key:Cmd+Shift+W), or Command+0 on a Mac; the status bar's Zoom to Fit button does the same. The page stays fitted as the window is resized, until you zoom or move it.
- [Page Width](ctl:ZoomPageWidth) makes the page as wide as the drawing area, from its top, with a little room at each side. It stays that wide as the window is resized, until you zoom or move the view sideways. You can scroll up and down without ending it.

A very large page can be fitted below 10%, and a small one past 1,000%.

## Pan & Zoom {#pan-zoom}

The Pan & Zoom pane shows a picture of the whole page, as it is drawn, with a rectangle for the part in view. Drag inside the rectangle to move the page, or click beside it to center the view there. After a click, or a rectangle you draw, the view glides there, unless [Enable transitions](topic:options#advanced) is off.

Drag a side or a corner of the rectangle to zoom. The rectangle keeps the shape of the drawing area. A side makes it larger or smaller about the middle of the opposite side, and a corner about its middle.

Drag beside the rectangle to draw a new one. The page shows what it covers when you let go. Do the same when no rectangle shows, as when you have moved far from the page or zoomed out far past it.

The picture follows your changes after a short pause. Until it is there, or when it cannot be made, outlines of the shapes stand for it. The shapes you select have an outline over the picture.

The slider beside the picture has ten positions. The bottom shows the whole page, and above it stand the next nine larger zooms: 25%, 50%, 75%, 100%, 150%, 200%, 400%, 600% and on in steps of 200%. Press a position to go to it, or drag the slider.

After you press the slider, the keys move it: Up and Right zoom in by one position, and Down and Left zoom out. Home goes to the top and End to the whole page.

When the zoom is none of these, the slider stands at the nearest position and the zoom does not change.
