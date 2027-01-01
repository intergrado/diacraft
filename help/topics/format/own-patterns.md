---
id: own-patterns
title: Make your own patterns
summary: Make a fill pattern, a line pattern or a line end of your own in Drawing Explorer, draw it, change it, copy it and delete it.
keywords: new pattern, own pattern, make pattern, create pattern, fill pattern, line pattern, line end, arrowhead, hatch, tile, dash, drawing explorer, pattern properties, duplicate pattern, delete pattern
site: no
---
A drawing can hold patterns that you draw yourself: a tile that fills a shape, a piece that repeats along a line, or a line end. You make them in Drawing Explorer, and every shape of the drawing can use them.

## Make a pattern {#own}

1. Open [Drawing Explorer](ctl:DrawingExplorer).
2. Right-click **Fill Patterns**, **Line Patterns** or **Line Ends** and choose **New Pattern...**
3. Type a name. With no name typed, DiaCraft finds one.
4. Under **Type**, choose what the pattern is for.
5. Under **Behavior**, choose the picture of how the pattern covers a shape or a line.
6. Tick **Scale with the drawing scale of the page** for a pattern that is measured in the drawing's own units, such as a brick on a floor plan.
7. Choose **OK**.

The pattern stands in its folder with nothing in it. The lists offer it when something is drawn in it.

## Draw it {#draw}

Right-click the pattern in Drawing Explorer and choose **Edit Pattern Shape**, or double-click it. It opens in a window of its own, where you draw it with the tools of the page. Close it with the cross on its tab, and choose **Yes** to put the drawing into the pattern and the shapes that have it. See [Edit a master](topic:edit-masters).

- **A fill pattern**: the box around the shape you draw is the tile, so one small circle becomes rows of circles that touch.
  - Group the shapes when you draw more than one. The box around the group is the tile then. Shapes that are not grouped repeat by the page of the pattern, and a small shape may show none of them.
  - To leave space between the copies, draw a larger rectangle around the circle, give it no line and no fill, and group the two.
- **A line pattern**: the box around the shape you draw is the piece that repeats, as high as the line is thick. Group the shapes when you draw more than one: shapes that are not grouped repeat by the page of the pattern.
- **A line end**: draw it pointing to the right, as one shape or one group. Its pin goes on the end of the line. The line stops at the back of the box around it. Where the last piece of the line is shorter than the box, that piece is drawn whole.

What you draw in black in a line pattern takes the color of the line, and other colors stay. A line end takes the color of the line whole. In a fill pattern, black takes the shape's **Background** color, and a white fill takes its **Foreground** color. Other colors, and white lines, stay as you drew them.

A line that you draw in a line pattern or a line end keeps its own thickness on every line. With a width of 0 pt, it is as thick as the line that has the pattern.

## Use it {#use}

A fill pattern stands at the end of the **Pattern fill** tiles of the Format Shape pane. A line pattern stands at the end of [Dashes](ctl:LinePatternGallery), and a line end at the end of [Begin Arrow](ctl:BeginArrowMenu) and [End Arrow](ctl:EndArrowMenu). See [Fill and line patterns from stencils](topic:custom-patterns).

## Change, copy or delete it {#change}

Right-click the pattern in Drawing Explorer:

- **Cut** and **Copy** put the pattern on the clipboard, and **Paste** adds it to this drawing or to another one.
- **Delete** asks first when shapes have the pattern, and so does **Cut**. The shapes stay, drawn with a solid fill or line, or with no line end. They have the pattern again when you paste it or make one of the same name.
- **Duplicate** adds a copy that you can change apart.
- **Pattern Properties...** changes the name and how the pattern covers. The type can change while no shape has the pattern.
- **Edit Pattern Shape** opens the pattern in its window: see [Draw it](#draw).
- **Show ShapeSheet** opens the cells of what you drew.
- **Rename** types a new name, as F2 does.

Every shape that has the pattern follows a change, and keeps the pattern when you rename it. Each choice is one undo step.
