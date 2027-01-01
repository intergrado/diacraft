---
id: set-the-language
title: Set the language of text
summary: Mark text, shapes or the drawing as being in a language, turn off spell checking for shapes, and keep the list of your editing languages.
keywords: language, proofing, set proofing language, mark selected text as, editing languages, language preferences, do not check spelling, preferred language, status bar
site: no
---
Every run of text has a language. DiaCraft keeps it in the drawing, and it says which language the text is in. [Misspelled words](topic:edit-text#spelling) are marked while you edit a text, in the language of each word.

## Set the language of text {#window}

1. Select the characters, the shapes or nothing at all.
2. Choose **Review**, **Language**, [Set Proofing Language](ctl:SetLanguage), or click the language on the status bar.
3. Choose a language in the list. Your editing languages stand first. Type in **Find a language** to narrow the list.
4. Choose **OK**.

What takes the language depends on what you had selected:

- **Characters selected** while you type: those characters take the language. With only a cursor, the whole text of the shape does.
- **Shapes selected**: all their text takes the language.
- **Nothing selected**: the window is titled **Language of the drawing**, and it sets the drawing's own language. No text is changed.

Tick **Do not check spelling** to leave the shapes unchecked. It applies to the whole shape, not to the characters. The box is half ticked while the shapes selected differ.

Each **OK** is one step that [Undo](cmd:edit.undo) takes back. A program sends [Format Text](cmd:text.format) or [Set Document Language](cmd:document.language) instead.

## Your editing languages {#editing}

Choose **Review**, **Language**, [Language Preferences](ctl:LanguagePreferences), or the **Language** page of Options.

- **Add a language** adds one to the list. Type in the box to find it.
- **Remove** takes the marked one off. The last one stays.
- **Set as Preferred** puts the marked one first.

The preferred language is the language of new drawings. A drawing that states no language is read in it too. A drawing keeps its own languages when you change the list.

Your editing languages also decide some controls of the ribbon. **Left-to-Right** and **Right-to-Left** show for a right-to-left language. **Vertical Text** shows for an East Asian language. They also show when the drawing holds such text.

## The language on the status bar {#status}

The bar names the language of the text where the cursor is, of the first shape selected, or else of the drawing. Click it to open the window above.
