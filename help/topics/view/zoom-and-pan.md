---
id: zoom-and-pan
title: Zoom and move around the page
summary: Zoom the drawing with the wheel, the keys, the status bar, the Zoom dialog or the magnifier, fit the page, and move it.
keywords: zoom, zoom in, zoom out, magnify, magnifier, fit, fit to window, page width, percentage, pan, scroll, wheel, slider, pinch
site: no
---
The drawing can be zoomed from 1% up to a top that depends on the page and the screen. The top is at least 1,000%, and more on a small page.

On a Letter page the top is about 2,479% on a screen at 125% scaling and 3,098% at 100%. At 100% a paper inch is shown its real size on a screen of the system's usual density.

## Zoom with the wheel or a pinch {#wheel}

Hold Ctrl (Command on a Mac) and turn the wheel over the drawing: forward zooms in and back zooms out.

Each notch goes to the next zoom of a fixed list, and the point under the pointer stays where it is. The list runs from 1% through 10%, 25%, 50%, 75%, 100%, 133%, 167%, 200%, 400% and 1,000% up to 3,000%.

From a zoom between two of them, a notch goes to the next one that way. A step that would pass the page's top stops on it.

On a trackpad, a pinch zooms smoothly about the pointer. The wheel without Ctrl scrolls the page, and a drag with the middle button moves it. On a touch screen, fingers move and zoom the page: see [Use a touch screen](topic:touch-screens).

## Zoom with the keys {#keys}

[Zoom In](cmd:view.zoomIn), [Alt+F6](key:Alt+F6) or [Ctrl+=](key:Cmd+=), goes to the next zoom of the list that is at least a quarter larger. While you type in a shape, [Ctrl+=](key:Cmd+=) is Subscript instead. [Zoom Out](cmd:view.zoomOut), [Alt+Shift+F6](key:Alt+Shift+F6) or [Ctrl+-](key:Cmd+-), goes to the next one at least a fifth smaller. The middle of the drawing area stays where it is.

These keys zoom the drawing only, never the ribbon, panes or dialogs. While a dialog, the File view or a shape's text is open, Ctrl with Plus or Minus (Command on a Mac) does nothing.

## Zoom with the status bar {#status-bar}

- The slider runs from 10% at its left end to 400% at its right end, with 100% in its middle. Press or drag on it to set the zoom.
- The plus and minus buttons beside it step the zoom between 10% and 400%.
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
- [Page Width](ctl:ZoomPageWidth) makes the page as wide as the drawing area, from its top.

A very large page can be fitted below 10%, and a small one past 1,000%.

## Pan & Zoom {#pan-zoom}

The Pan & Zoom pane shows a picture of the whole page, as it is drawn, with a rectangle for the part in view. Drag the rectangle to move the page, drag one of its corners to zoom, or press the page to center the view there.

The picture follows your changes after a short pause. Until it is there, or when it cannot be made, outlines of the shapes stand for it. The shapes you select have an outline over the picture.

The slider beside the picture has ten positions. The top is the largest zoom, and the bottom shows the whole page. Press a position to go to it, or drag the slider. From the top down, the positions between the two ends are 1,013%, 800%, 587%, 400%, 200%, 147%, 100% and 73%.

The top is 1,173%. When you go there in one move from the whole page, it is 400%.

After you press the slider, the keys move it: Up and Right zoom in by one position, and Down and Left zoom out. Home goes to the top and End to the whole page.

When the zoom is none of these, the slider stands at the nearest position and the zoom does not change.
