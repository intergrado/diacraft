---
id: format-text
title: Format text with the Text dialog
summary: The Text dialog's six tabs: font, character spacing, paragraphs, the text block, tab stops and bullets, all in one undo step.
keywords: text dialog, font, size, case, superscript, subscript, double underline, double strikethrough, language, transparency, scale, spacing, indent, line spacing, margins, tab stops, bullets
site: no
---
The Text dialog sets every property of the text of the shapes you selected, or of the characters you selected in the text box that is open. Nothing changes until you choose **OK**, and then everything you changed is one step that one undo takes back. **Cancel** and Escape change nothing.

## Open the dialog {#open}

1. Select one or more shapes, or select some characters in a text box.
2. Choose the launcher at the corner of the Font group ([Font](ctl:FontDialog)) or of the Paragraph group ([Paragraph](ctl:ParagraphDialog)), or press F11 (Command+T on a Mac).

Each box shows what the selection has. A box is blank when the shapes differ in it, and a blank box that you leave alone changes nothing.

## Font {#font}

- **Font**: type part of a name to narrow the list, then choose a face.
- DiaCraft carries **Caveat**, a handwriting face, so it is always in the list. The browser version fetches it when a drawing first needs it. A drawing keeps the name of a face, so another program shows Caveat only on a computer that has it.
- The desktop app also carries **Noto Sans JP** and **Noto Sans SC** for Japanese and Simplified Chinese words. The browser version fetches one of them when the window is shown in Japanese or Simplified Chinese.
- To draw the lines and fills of a whole drawing as if by hand, see [Draw a whole drawing as if by hand](topic:hand-drawn).
- Caveat's letters are small for their size and its lines are thin, so give a label set in it a larger size than usual.
- Every DiaCraft app, the web app too, carries **DejaVu Sans**. It is the face of the themes the BPMN Diagram, Basic Flowchart and other templates start with. So their words break into lines the same way on every computer.
- **Size**: type a size in points, or choose one from the list beside the box (6 to 60 points).
- **Bold** and **Italic**.
- **Case**: Normal, All Caps, Initial Caps or Small Caps. Case changes how the letters show, never the text itself.
- **Position**: Normal, Superscript or Subscript.
- **Underline** and **Strikethrough**: (none), Single or Double. A box is blank where the text differs. The buttons on the Home tab set the single line only.
- **Language**: the language of the text. Type words of a name or a tag such as fr-FR, in any order, to narrow the list.
- **Transparency**: from 0% (opaque) to 100% (clear). Type a percentage or move the slider.
- **Color**: a color of the palette, or **Other** for a color written as #RRGGBB.

## Character {#character}

- **Scale**: how wide the characters are, from 1% to 600%. Type a value or choose one from the list.
- **Spacing**: Normal, Expanded or Condensed, by the amount in **By**, in points. By is grayed while the spacing is Normal. Where the shapes selected differ, By is empty: type a number there.

## Paragraph {#paragraph}

- **Alignment**: Left, Centered, Right, Justified or Distributed.
- **Before text**, **After text** and **First line**: the indents. A negative First line makes a hanging indent.
- **Space before**, **Space after**: the space around each paragraph, in points.
- **Line spacing**: a percentage of the text's size, such as 120%, or an exact height, such as 14 pt.

Indents are shown in millimeters on a page with metric rulers and in inches on any other. You may type any unit, such as 6 mm or 0.25 in, and the box keeps it. So do the boxes for spacing and margins.

## Text Block {#text-block}

- **Vertical alignment**: Top, Middle or Bottom.
- **Margins**: the space between the edges of the text block and the text, in points.

The tab does not set a text background.

## Tabs {#tabs}

The list shows the tab stops of the whole text, with their alignment. A text may have several paragraphs on different stops. The list then shows the stops of the first paragraph when you select the shape, and those of the caret's paragraph when you edit the text. **OK** leaves the text one set of stops, which every paragraph uses.

1. Type a place in **Tab stop position** and choose Left, Center, Right or Decimal.
2. Choose **Add**. To change a stop, select it in the list, change the place or the alignment and choose **Modify**.
3. **Remove** takes out the stop selected, and **Remove All** every stop.

When the shapes selected have different tab stops, the list shows the stops of the first shape you selected. When you dragged a box round them, it shows those of the one at the back.

Number the stops of the list from the left: the first, the second, and so on. **OK** compares the list with how it opened, stop by stop in that order. In each place, every shape selected:

- takes the stop you see where you changed a stop or added one;
- has no stop where the list lost one;
- keeps its own stop everywhere else.

So a shape with 1 inch, and a list that opened as 2 inches and ended as 0.5 inch and 2 inches, ends with 0.5 inch and 2 inches. The stops are then in order of place, and a stop never sits at a place another already holds.

A list that ends as it opened changes nothing, except that **Remove All** on an empty list still takes every shape's stops away. **OK** makes one step. If a shape's stops cannot be written back, **OK** says so and nothing changes.

A selected group counts as one shape. The list shows the group's own stops, which are none unless you gave it some. **OK** gives the group and every shape inside it the same change. Select a shape inside the group to see its own.

**Default tab stops** is the distance between the stops a tab goes to past the last stop of the list. A text holds at most 60 stops.

A stop past the right edge of the text is not used: the tab goes to the next default stop. A Center or Decimal stop moves its text left rather than past that edge.

## Bullets {#bullets}

Choose a style, or **None** to take the bullets away. The boxes below are grayed while None is chosen.

- **Bullet characters**: characters that stand in for the mark.
- **Bullet font size**: a percentage of the paragraph's first character, such as 80%, or a size, such as 14 pt.
- **Text position**: how far from the bullet's start the text after it starts. At 0, the text of the first line starts at the next stop to the right of the bullet: the left indent, or a default tab stop.
