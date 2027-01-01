---
id: spelling-from-programs
title: Check spelling from a program
summary: How a script or an agent checks the spelling of a drawing or a text, corrects words and keeps a custom dictionary.
keywords: spelling, spell check, proofing, dictionary, custom words, ignore, autocorrect, agent, script, command line, mcp, program, automate
site: no
---
A script or an agent can check the spelling of a drawing, correct words and keep your own word list. The commands run from the command line and the MCP server, as they do in the window's control channel. In the window, [Spelling](topic:check-spelling) (F7) does the same word by word.

## Find {#find}

`spelling.check` lists the misspelled and repeated words of the drawing, with suggestions. `spelling.next` finds one after another, going round the drawing and back to where it started. `spelling.check_text` checks a text before you write it into a shape.

```sh
diacraft-cli run --cmd spelling.check_text --params '{"text":"teh cat"}'
```

Only text of shapes is read. Text that is not drawn, and shapes marked **Do not check spelling**, are left alone. A language with no dictionary is not checked, and the answer names it.

## Correct {#correct}

`spelling.change` and `spelling.change_all` replace a word, and `spelling.delete` takes out a repeated word. Each is one undo step. A change is refused if the text changed since you found the word. Give back the `nth` of what you found: it tells two shapes of one ID apart.

`spelling.ignore` leaves one place alone, and `spelling.ignore_all` leaves a word alone everywhere. Both last until another drawing is made or opened.

## Your words {#words}

`dictionary.add_word` adds a word to your custom dictionary. The first word makes `Custom.dic`. `dictionary.list`, `dictionary.new` and `dictionary.attach` handle several lists, each for all languages or one.

`proofing.options` sets what is skipped, such as words in capitals or words with numbers. These settings are yours: they are never written into a drawing.

## AutoCorrect {#autocorrect}

`autocorrect.options` turns the corrections on and off, such as two initial capitals and curly quotes. With nothing to set it shows them. `autocorrect.entries` shows the replacement list of a language, `autocorrect.set_entry` and `autocorrect.remove_entry` change it, and `autocorrect.exceptions` changes the exceptions. These settings are yours too.

`text.autocorrect` applies a correction that you give it to the text of a shape, as one undo step. DiaCraft never corrects a text that a program writes.

## Dictionaries {#dictionaries}

English is built into the desktop programs. Other languages come from your system's Hunspell dictionaries or from a file you add with `language.add_dictionary`. `language.dictionaries` shows what was found. In the browser a dictionary you add lasts until the page is closed, and `language.remove_dictionary` takes out one added in the same visit.
