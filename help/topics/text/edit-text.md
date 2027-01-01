---
id: edit-text
title: Type and edit text on a shape
summary: Edit a shape's text where it stands, select and replace it, add a text box, across or vertical, and finish or undo the change.
keywords: text, edit text, type, label, F2, double click, caret, select all, text box, vertical text box, text block, escape, undo, spelling, misspelled, red underline, enter, new line, shift enter, finish text
unlisted: no
site: no
---
You edit a shape's text where the shape shows it, in the shape's own font, size, color and alignment.

## Start editing

- To replace a label, select the shape and type. The first letter replaces the label, and the caret blinks just after it. Keep typing to add more text.
- With several shapes selected, typing, or [F2](key:F2), edits the shape you selected first. The others are no longer selected, and their text does not change.
- To edit the existing label, double-click the shape, or select it and press [F2](key:F2). The whole label is selected in pale blue. Click in the text or press an editing key, such as an arrow key, to show the caret.
- In a table of an OpenDocument drawing, double-click the cell. See [OpenDocument drawings](topic:opendocument-drawings#tables).

The text block has a dotted outline while you edit. The resize handles, the rotation handle and the arrows that join shapes are hidden.

## Change the text

- Type to replace what is selected.
- Click in the text to put the caret there, or drag over characters to select them.
- Press [Enter](key:Enter) for a new line. With **Pressing ENTER commits shape text** ticked in [Options](topic:options#advanced), press [Shift+Enter](key:Shift+Enter) instead.
- Select characters and press a button of the Home tab, such as [Bold](ctl:Bold), to format only those characters.

A field, such as a date or a page number, shows where it stands in the text. It is named again under the block, and you cannot type into it.

## Finish {#finish}

- Press [Esc](key:Escape), or [Ctrl+Enter](key:Cmd+Enter).
- Press [Enter](key:Enter), when **Pressing ENTER commits shape text** is ticked. It is off at first: see [Options](topic:options#advanced).
- Or click on the page away from the text.

While a menu of the ribbon or the card of a folded group is open, [Esc](key:Escape) closes that and leaves the text open. Press it again to finish.

What you typed is kept and shows at once. Editing that changes nothing leaves the drawing as it was.

[Undo](cmd:edit.undo) takes the whole change back in one step. While the text is open and you have typed nothing yet, [Ctrl+Z](key:Cmd+Z) takes back the last change to the drawing and leaves the text open. Putting the shape in front or behind, flipping it or turning it by a quarter keeps the text open too.

## Misspelled words {#spelling}

While you edit a text, a red wavy line marks each word that no dictionary of its language knows, and a word written twice. The word you are typing is not marked until you move on from it. Marks show only while the text is edited: they are never saved, printed or exported.

Right-click a marked word, or press [Shift+F10](key:Shift+F10) with the caret on it, for:

- up to five suggestions, or **No suggestions**. Choose one to put it in place of the word;
- **Ignore All**, which leaves the word alone until you make or open another drawing;
- **Add to Dictionary**, which keeps the word in your own dictionary;
- **Spelling...**, which opens the [Spelling](topic:check-spelling) window at the word.

A word written twice offers **Delete Repeated Word**, **Ignore** and **Spelling...**. **Ignore** leaves that place alone until you close the drawing. [Undo](cmd:edit.undo) while the text is open puts a replaced word back.

A dictionary that is still loading, or cannot be had, is named under the text. The browser version brings English only, and fetches it from its own site the first time you edit such a text. For another language, add a dictionary in [Options](topic:options#language): it is kept until you close the page.

## Add a text box

1. Choose [Text](ctl:TextTool) on the Home tab.
2. Click a blank part of the page, or drag a box. The caret blinks on the first line of the empty box.
3. Type the words, then finish as above.

A box you leave empty is not made.

While the box is open you can format it with the Home tab, the toolbar over the text, the keys or the Text dialog. The box stays open. The next shapes you draw keep their formatting.

- Letter formats such as [Bold](ctl:Bold) go to the words you selected. With no words selected, they go to all the words and to what you type next.
- Paragraph formats go to all the box's text.
- Fill and line wait until the box is made.

On the Insert tab, [Text Box](ctl:TextBoxInsertMenu) and its row [Draw Horizontal Text Box](ctl:TextBoxInsertHorizontal) pick the same Text tool.

The Text Box button takes the last row chosen from its arrow. After you choose [Vertical Text Box](ctl:TextBoxInsertVertical), it turns on the vertical tool. Choose Draw Horizontal Text Box to go back to the Text tool. The button always reads Text Box; its tip names the tool it turns on.

## Add a vertical text box

1. On the Insert tab, open the arrow of [Text Box](ctl:TextBoxInsertMenu) and choose [Vertical Text Box](ctl:TextBoxInsertVertical).
2. Click a blank part of the page, or drag a box. A click makes a tall, narrow box, 0.32 inches wide and 2.11 inches tall, with the place you clicked near its right side. A drag makes a box of the size you drag.
3. Type the words, then finish as above.

When you finish, the words run down the box: East Asian letters stand upright, and other letters lie on their sides. While you type, they are shown across. [Vertical Text](ctl:TextDirectionVertical) on the Home tab turns the text of any shape between the two. It shows with an East Asian editing language or text.

## Move or turn a connector label

On a connector you draw, the label starts halfway along the line. Select [Text Block](ctl:TextBlockTool) on the Home tab, click the connector, then drag the visible text. Dragging works with the label at its original size.

A connector you draw gets a white background behind its label once, so a `TextBkgnd` value you set for it in its [ShapeSheet](topic:shapesheet-design-tab) stays, also 0 for no background.

When a connected shape moves, the label follows the new path at that fraction of its length and keeps its distance to the same side.

Drag the rotation handle to turn the text. Turning alone leaves the label where it started. The label keeps the direction you chose when the connector reroutes.

## Limits

- A shape or a text block that is turned is edited upright, over its middle. The text turns back when you finish.
- Vertical text is edited from left to right.
