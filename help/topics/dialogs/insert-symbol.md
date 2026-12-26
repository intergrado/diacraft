---
id: insert-symbol
title: Insert a symbol into text
summary: Put a symbol such as ©, € or → into a shape's text, from the Symbol menu or from the More Symbols dialog, which shows every character of a font.
keywords: symbol, symbols, special character, character, insert symbol, more symbols, copyright, trademark, degree, euro, arrow, math, greek, bullet, unicode, unicode block, character code, code point, hex, font, em dash, en dash, nonbreaking space, soft hyphen, quotation mark, ellipsis, recently used
description: Put a symbol such as a copyright sign, a currency sign, an arrow or a Greek letter into a shape's text with DiaCraft's Symbol menu or More Symbols dialog.
---
A symbol is a character you cannot easily type, such as ©, ° or →. DiaCraft puts it into the text of a shape.

## Where the symbol goes {#where}

- With a shape's text open for typing, the symbol goes where the caret is. Characters you selected in the text are replaced by it, and the text stays open after it.
- With one shape selected and its text not open, the symbol goes at the end of its text.

With neither, **Symbol** is grayed. It is grayed too for a shape whose text is locked, and its tip says so. Each symbol you insert is one step that [Undo](cmd:edit.undo) takes back.

## The Symbol menu {#menu}

On the Insert tab, in the Text group, choose **Symbol**. The menu lists the symbols a drawing's text most often needs, such as [© Copyright](ctl:SymbolCopyright), [° Degree](ctl:SymbolDegree), [€ Euro](ctl:SymbolEuro) and [• Bullet](ctl:SymbolBullet). Choose one to insert it at once.

## The More Symbols dialog {#dialog}

Choose [More Symbols](ctl:SymbolsDialog) at the foot of the menu. The dialog, titled **Symbol**, has two tabs: **Symbols**, which shows every character of a font, and [Special Characters](#special). It opens on **Symbols**.

- **Font**: the list opens on the font of the text where the symbol goes. Type in the box at its head to narrow it by name, and press Enter to take the first font found.
- **Subset**: the sets Common, Currency, Arrows, Math, Greek and Shapes, and then the Unicode blocks the font has a character in, such as Basic Latin or Number Forms.
- The grid: the characters of the subset. A block shows what the font draws. A set shows all of its characters, and one the font lacks is drawn by another font, as on the page. Rest the pointer on a character to see its code, such as U+00A9.
- The character you chose, shown larger, and **Character code**.

A click chooses a character. With the grid active, the arrow keys, Home, End, Page Up and Page Down move the choice.

Choose **Insert**, press [Enter](key:Enter) or double-click the character: it goes into the text and the dialog closes. When the font you chose is not the text's own, the character keeps that font, if the font has it. **Close** or [Esc](key:Escape) closes the dialog with nothing inserted. **Insert** is grayed until you choose a character.

## Go to a character code {#code}

Type a code in **Character code**, in hexadecimal, with or without `U+`, and press Enter. The dialog shows the Unicode block of the character and chooses it. When the code leads nowhere, the grid stays and a line says why:

- the code is no number;
- it is past the last character;
- it is half of a surrogate pair;
- the font does not have the character;
- the character has nothing to show, as a space has.

## Recently used symbols {#recent}

Under **Character code**, the row **Recently used symbols:** holds the last sixteen characters you put in, newest first, from the Symbol menu, from this dialog or from Special Characters. It is kept with your settings, so it is there after you close DiaCraft.

A click chooses the character. When the font on view has it, the grid goes to it, as when you type its code. When the font lacks it, the grid stays and the character goes in with the font of the text. A double-click puts it in.

## Special characters {#special}

The tab **Special Characters** lists characters that are hard to find or that look like others, each with its name and code:

- Em dash, En dash, Nonbreaking hyphen and Optional hyphen, also called a soft hyphen;
- Em space, En space, Thin space and Nonbreaking space;
- Ellipsis, and the opening and closing single and double quotation marks;
- Copyright, Registered, Trade mark, Section and Paragraph.

A thin box stands for a character that shows nothing.

Click a row, or move with the arrow keys, Home and End, and choose **Insert**, press [Enter](key:Enter) or double-click. The character goes in with the font of the text, whichever font the tab **Symbols** shows.

## In a browser {#browser}

The web version cannot read the fonts of your computer. The Font list there holds the fonts built into DiaCraft.
