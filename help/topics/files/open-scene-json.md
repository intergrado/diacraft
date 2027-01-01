---
id: open-scene-json
title: Open an Excalidraw drawing
summary: Open an Excalidraw scene as an editable drawing, read its import notes and save a DiaCraft file.
keywords: excalidraw, scene, json, open, import, drawing, clipboard, png, svg
site: no
---
An Excalidraw scene opens as a new drawing on the desktop or in the browser. Its rectangles, ellipses, diamonds and text become editable shapes. The file you open stays as it was.

A `.json` file that holds shapes copied in Excalidraw opens the same way. To add shapes to the drawing that is open, copy them in Excalidraw and [paste them](topic:copy-and-paste#excalidraw).

A PNG or SVG picture can hold the scene that made it, when Excalidraw or DiaCraft exported it so. Open the picture to edit the shapes. The picture stays as it was. If its scene is damaged, DiaCraft says so and keeps your current drawing.

To use such a picture as a picture, open or make a drawing and choose **Insert** > **Pictures**, or drop the file on the page.

## Open the file

1. Choose [Open](cmd:file.open) from the File view.
2. On the desktop, choose **Excalidraw scenes** for `.excalidraw`, `.json` or `.png`, or **SVG drawings** for `.svg`. In the browser, choose Drawings, stencils and templates; some browser choosers show no named filter.
3. Read the card over the drawing. It lists appearances that were approximated or left out, with counts.

## How shapes and text look {#look}

The scene's positions and rotations set the drawing's layout. Camera zoom and scroll settings do not change it.

- Text stays editable, but its font may be replaced when that font is unavailable.
- Text in Excalidraw's hand-drawn fonts (Virgil and Excalifont) keeps the font's name. Where your computer has no such font, DiaCraft draws it in its handwriting face. The browser version fetches that face the first time a drawing needs it.
- Text in Excalidraw's code fonts (Cascadia and Comic Shanns) keeps the font's name too. Where your computer has no such font, DiaCraft draws it in a font whose letters all have the same width.
- A text that sizes itself in Excalidraw never wraps: its text block is as wide as its longest line.
- Shapes drawn by hand open as sketched shapes. The wobble is DiaCraft's own, so it is close to the scene's and not the same. A line with a great many points is drawn clean, and the card says so.
- Hatched fills open as fill patterns. A zigzag hatch opens as straight hatching, and the card says so.
- Colors keep their transparency. A line with no width given is two pixels wide. Dashed and dotted lines are half a pixel wider than their width.
- Rounded rectangles and diamonds keep rounded corners, drawn as circular arcs. An ellipse cut to a slice opens as that slice.
- Files that older versions of Excalidraw wrote keep their rounded corners, fonts and text sizes.
- Embedded elements appear as labeled rectangles. A sticky note appears as a filled rectangle whose label stays a separate text.
- An element of a type DiaCraft does not know is left out and counted.

## Repairs {#repairs}

DiaCraft repairs a damaged or unusual file as it opens it, and the card counts each repair:

- a scene with no elements is an empty drawing;
- an element with a missing or repeated id gets a new one;
- a missing position or size is 0, and a negative size is turned positive;
- a line with fewer than two points gets two;
- of a value written twice the last one counts;
- groups or frames that hold each other are taken apart;
- an entry that is no element is left out, and a label or end reference that says nothing is skipped.

Excalidraw deletes some things when it opens a file, and so does DiaCraft. It leaves out texts with no words, shapes with no width and no height, and arrows whose ends are in the same place. The card says how many. A freehand stroke of one point stays: it is a dot.

## Groups, lines and labels {#structure}

- Locked shapes cannot be selected or edited.
- A group stays a group when its shapes follow one another in the drawing order. Any other group is taken apart, so that each shape stays in front of the same shapes as before, and the card reports it.
- Lines and arrows keep their saved path points. Curved routes use straight segments.
- Only the ends of arrows attach to shapes. An attached end is glued to a connection point, so it follows the shape when you move it, but not always the way it does in Excalidraw. An end whose shape is missing stays free.
- The label of a rectangle, an ellipse, a diamond or an arrow can be edited, and it moves with its shape. A label whose shape is missing stays a text of its own. The card says where a label is laid out differently.
- Freehand strokes and closed line polygons become editable vector paths. A stroke or line with a fill color that ends near its start is closed and filled.
- A freehand stroke is as thick as in Excalidraw, but its smoothing and pressure use one fixed width, reported in the card.

## Pictures, frames and pages {#pictures}

- Embedded PNG, JPEG, GIF, BMP, WebP and SVG pictures keep their placement, flips and crop. Reused pictures share their embedded data.
- A picture whose crop cannot be used is shown whole, and the card counts it. Missing or unsupported pictures use editable placeholders. Remote addresses are never fetched.
- A picture keeps the transparency that its own file holds. When the scene makes the whole picture paler, DiaCraft does not, and the card says so.
- Frames become editable named boundaries with a thin gray outline, named Frame or AI Frame when the scene gives no name.
- The shapes of a frame move together when they follow one another in the drawing order and no group stands in the way. The others stay separate, to keep that order.
- Frame clipping is approximated: all outside content stays visible.
- Page colors use a background page. A duplicated page keeps its color when either page is resized. Transparent backgrounds use normal paper and export settings.

## Save the drawing

Choose [Save As](cmd:file.save_as) to give the new drawing a file. The first type offered is the Excalidraw scene, with the name of the file you opened: see [Save a page as an Excalidraw scene](topic:save-excalidraw-scenes).

Choose `.diacraft` to keep everything you add in DiaCraft. The file you opened is written only when you agree to replace it. A refused import keeps your current drawing, its changes and its undo history.

## Use the command line

Use `diacraft-cli convert scene.json --out drawing.diacraft` to write a native drawing. A `.vsdx` target also works. Use `diacraft-cli export scene.json --out page.svg` for a picture; PNG and PDF are available too. The result keeps the import notes so you can review approximations before using the output.

