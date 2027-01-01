---
id: autocorrect
title: Correct text as you type
summary: AutoCorrect puts common slips right while you type in a shape. Choose its rules, your own replacements and the exceptions.
keywords: autocorrect, auto correct, correct as you type, replace text, replacement list, smart quotes, curly quotes, fractions, ordinals, dashes, arrows, faces, capitals, exceptions, undo correction
site: no
---
**AutoCorrect** puts common slips right while you type the text of a shape. Choose its rules and your own replacements in the window of [AutoCorrect Options](cmd:window.autoCorrectOptions): **File**, **Options**, **Proofing**, then **AutoCorrect Options...**.

## What is corrected {#rules}

Every rule is on at first. A word is corrected as you finish it, for example with a space or a full stop.

- Two capitals at the start of a word: `TWo` becomes `Two`.
- The first letter of a sentence takes a capital.
- The English names of days take a capital.
- A word typed with Caps Lock on: `hELLO` becomes `Hello`.
- A text of your replacement list: `teh` becomes `the`, and `(c)` becomes ©.
- Straight quotes become the curly quotes of the language.
- `1/2`, `1/4` and `3/4` become one character each, in American English.
- The letters of an ordinal such as `1st` are raised, in English.
- Two hyphens between spaces become a dash.
- `-->`, `:)` and the like become arrows and faces.

Nothing is corrected in a hyperlink, in a shape marked **Do not check spelling**, in text of no language or in text that a program puts in a shape.

## Undo one correction {#undo}

Press [Undo](cmd:edit.undo) right after a correction. It takes back the correction and leaves what you typed.

## Turn a rule off {#turn-off}

Open the window of **AutoCorrect Options...**. Each rule has a box on the **AutoCorrect** tab or the **AutoFormat As You Type** tab. Clear the box and choose **OK**. **Cancel** or [Esc](key:Escape) closes the window and changes nothing.

## Your own replacements {#replacements}

On the **AutoCorrect** tab, choose the **Language** of the list. English comes with a list of common mistakes and four symbols. The other languages start empty.

- Type the text to look for in **Replace** and what it becomes in **With**, then choose **Add** or press [Enter](key:Enter).
- A text already in the list makes the button read **Replace**.
- Click a pair to put it in the two boxes. **Delete**, or [Delete](key:Delete) on the pair, takes it out. A pair of DiaCraft's own list that you delete stays deleted.

A list holds at most 10,000 pairs. The text to look for has at most 64 characters, and its replacement at most 1,024.

## Exceptions {#exceptions}

Choose **Exceptions...** on the **AutoCorrect** tab.

- **First Letter** lists abbreviations, such as `e.g.`, after which no capital is made.
- **INitial CAps** lists words that keep two capitals, such as `IDs`.

Type a word with no space and choose **Add**. **Delete** takes out a word of your own. The entries that DiaCraft carries stay.

The window's **OK** keeps your words in the AutoCorrect window, and they are saved when you choose **OK** there.

## Where they are kept {#kept}

The rules, the lists and the exceptions are settings of yours. They are never written into a drawing, and they make no undo step. In the browser version they are kept in the browser's storage.
