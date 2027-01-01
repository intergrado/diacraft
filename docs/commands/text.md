# Text commands

<!-- generated: commands text -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `autocorrect.entries` | Show AutoCorrect Entries | Review > Proofing |  | language: text, optional, the language whose list is shown, as a tag such as en-US (default: the drawing's language) | query |
| `autocorrect.exceptions` | AutoCorrect Exceptions | Review > Proofing |  | list: initial_caps or first_letter, the list to change; add: text, optional, a word to add, of at most 64 characters with no space; remove: text, optional, a word of your own to take out | edit |
| `autocorrect.options` | AutoCorrect Options | Review > Proofing |  | two_initial_capitals: boolean, optional, correct two initial capitals; sentence_capitals: boolean, optional, capitalize the first letter of a sentence; day_names: boolean, optional, capitalize the names of days; caps_lock: boolean, optional, correct accidental use of the Caps Lock key; replace_text: boolean, optional, replace text as you type; smart_quotes: boolean, optional, straight quotation marks become curly ones; fractions: boolean, optional, one character for 1/4, 1/2 and 3/4; ordinals: boolean, optional, raise the letters of ordinals such as 1st; dashes: boolean, optional, a dash for two hyphens between spaces; arrows_and_faces: boolean, optional, symbols for arrows and faces | edit |
| `autocorrect.remove_entry` | Delete AutoCorrect Entry | Review > Proofing |  | language: text, the language of the list, as a tag such as en-US; typed: text, the typed text of the entry to delete | edit |
| `autocorrect.set_entry` | Add AutoCorrect Entry | Review > Proofing |  | language: text, the language of the list, as a tag such as en-US; typed: text, what is typed, at most 64 characters; replacement: text, what it becomes, at most 1,024 characters | edit |
| `dictionary.add_word` | Add to Dictionary | Review > Proofing |  | word: text, one word of at most 64 characters; dictionary: text, optional, the name or file of the dictionary (default the default one, made as Custom.dic when there is none) | edit |
| `dictionary.attach` | Attach Custom Dictionary | Review > Proofing |  | file: text, the path of a word list to copy in, one word a line in UTF-8 or UTF-16; language: text, optional, all or a language tag (default all) | edit |
| `dictionary.clear` | Clear Custom Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary whose every word is removed | edit |
| `dictionary.detach` | Remove Custom Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary to take off the list, its file staying | edit |
| `dictionary.list` | List Custom Dictionaries | Review > Proofing |  | none | query |
| `dictionary.new` | New Custom Dictionary | Review > Proofing |  | name: text, the dictionary's name; language: text, optional, all or a language tag such as en-US (default all) | edit |
| `dictionary.remove_word` | Remove from Dictionary | Review > Proofing |  | word: text, the word; dictionary: text, optional, the name or file of the dictionary (default the default one) | edit |
| `dictionary.set_default` | Set Default Dictionary | Review > Proofing |  | dictionary: text, the name or file of the dictionary Add writes to | edit |
| `dictionary.set_language` | Set Dictionary Language | Review > Proofing |  | dictionary: text, the name or file of the dictionary; language: text, all or a language tag | edit |
| `dictionary.words` | Show Dictionary Words | Review > Proofing |  | dictionary: text, optional, the name or file of the dictionary (default the default one) | query |
| `document.language` | Set Document Language | Review > Language |  | language: text, the drawing's language as a language tag such as en-US or fr-FR, never no language. It is written to DocLangID and to the language of the core properties together, in the tag's canonical case, and no run of text is rewritten | edit |
| `edit.find` | Find | Home > Editing |  | what: text, what to find, up to 1,024 characters. The special characters are ^t a tab, ^l a manual line break, ^- an optional hyphen, ^? any one character and ^^ a caret; scope: selection, page or all, default page. With selection it looks in `ids` and the shapes inside them, and with all in every page in the order they are numbered: the foreground pages, then the background pages; page: whole number, optional. The id of the page for the scope selection or page (default: the first page holding all of `ids`, else the first page that is not a background); ids: array of whole numbers. The shapes selected, for the scope selection; in: array of text, shape_data, shape_name or user_cell, where to look. The default is ["text"]; match_case: true or false, default false; match_width: true or false, default false: full-width and half-width forms of a character are the same; match_kana: true or false, default false: Hiragana and Katakana are the same; whole_words: true or false, default false (a word is letters, digits and `_`, so `for` is not in `forest`); after: {page, id, place, row, offset}, optional, a match's place. The list starts at the first match after the characters before `offset` there, and goes round to the start of the scope when it reaches the end (see wrap); wrap: true or false, optional. The default is true, see after; limit: whole number from 1 to 10,000, default 100. The answer is {matches: [{page, id, place (text, shape_data, shape_name or user_cell), row, start, end (in characters of the text the place shows), shape_name, context}], truncated, wrapped, shapes, unread}. Its unread is the sections of shape data or user-defined cells with more than 20,000 rows in a shape, which are not read | query |
| `edit.replace` | Replace | Home > Editing |  | what: text, what to find, as in edit.find; with: text, what takes its place, at most 100,000 characters (empty takes the matches out). A replacement may write at most 64 MiB of text in all; scope: selection, page or all, as in edit.find; page: whole number, optional, as in edit.find; ids: array of whole numbers. The shapes selected, as in edit.find; in: array of text, shape_data, shape_name or user_cell, where to look. The default is ["text"], as in edit.find; match_case: true or false, default false; match_width: true or false, default false: full-width and half-width forms of a character are the same; match_kana: true or false, default false: Hiragana and Katakana are the same; whole_words: true or false, default false; at: {page, id, place, row, start, end}, optional, one match as edit.find lists it, so that only that one is replaced. It is an error if that match is gone, and without it every match in the scope is replaced, as one undo step. The answer is {replaced, shapes, pages, skipped: [{page, id, place, row, start, end, why}], skipped_total, locked, text_locked, unread, next: {page, id, place, row, offset}}. A match is left when it is in a field's result or in a cell a formula works out. It is also left when the result would not be allowed there (a name that is empty, text of a shape that is too long, a number in a cell of text). Every match of a shape on a locked layer is left, a member of a group by its own layers, and counted in locked as well as in skipped_total. A match in the text of a shape whose LockTextEdit is on is left too, and counted in text_locked and skipped_total: the shape's name, Shape Data and user cells are replaced, and with at such a match is refused in the lock's words. A call that replaces nothing because every match left is on a locked layer or in a locked text fails | edit |
| `language.add_dictionary` | Add Proofing Dictionary | Review > Language |  | aff: text, optional, the path of a Hunspell .aff file, with dic; dic: text, optional, the path of its .dic file; file: text, optional. The path of a zip archive or LibreOffice extension (.oxt) holding pairs, instead of aff and dic; language: text, optional, the language a single pair is for, when its name says none or another | edit |
| `language.at` | Show Language | Review > Language |  | ids: array of whole numbers, optional, the shapes whose text to read (a group is read through the shapes inside it, and its own words with them when it shows any), none for the drawing's language; page: whole number, optional. The id of the page (default: the first page holding all the shapes); start: whole number, optional, and with end. It reads only the characters from start up to end of the one shape named, counted in characters from 0 and not counting its fields, as text.format counts them. A point (start equal to end) reads the run before it, the one text typed there joins; end: whole number, optional, see start | query |
| `language.dictionaries` | Show Proofing Dictionaries | Review > Language |  | none | query |
| `language.editing` | Editing Languages | File > Options > Language |  | languages: array of text, optional, the person's editing languages as language tags such as en-US, the first the preferred one, replacing the list: at least one and at most 32, none twice and never x-none. Left out, the list is told and not changed. It is the person's setting and not the drawing's, with no undo step, and a program that keeps settings keeps it | query |
| `language.kinds` | Show Kinds of Text | Review > Language |  | none | query |
| `language.list` | List Languages | Review > Language |  | filter: text, optional, words each of which the tag or the English name of a language must hold, in any order and case, at most 256 characters, none keeps every language; in_document: boolean, optional, true to list only the languages the open drawing holds | query |
| `language.remove_dictionary` | Remove Proofing Dictionary | Review > Language |  | language: text, the language whose added dictionary is removed, never a system or shipped one | edit |
| `proofing.options` | Proofing Options | Review > Proofing |  | check_as_you_type: boolean, optional, marks while text is edited; hide_errors: boolean, optional, hide the marks; ignore_uppercase: boolean, optional, words in capitals are right; ignore_numbers: boolean, optional. Words with numbers are right; ignore_internet: boolean, optional, web, mail and file addresses are not read; flag_repeated: boolean, optional, flag a word written twice in a row; main_dictionary_only: boolean, optional, custom dictionaries are not used | edit |
| `spelling.change` | Change Spelling | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; nth: whole number, optional. Which of the shapes of that id on the page, counted from 0 (default 0); start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; word: text, the word expected there. It is refused when the text changed under it; to: text, what takes its place | edit |
| `spelling.change_all` | Change All Spellings | Review > Proofing |  | word: text, the word to change wherever it is a whole word, in any case; to: text, what takes its place, in the case of what it replaces; language: text, optional. Only words in runs of this language; resume: object, optional. A position of spelling.next to go on from, which the answer gives moved to where the text has it after the change; until: object, optional, where the walk ends, moved the same way | edit |
| `spelling.check` | Check Spelling | Review > Proofing |  | ids: array of whole numbers, optional, the shapes to check, a group with its members, none for the whole page or drawing; page: whole number, optional. The id of the one page to check, or of the page holding ids; max: whole number, optional, the most findings, from 1 to 10000 (the default); budget: whole number, optional. Bytes of text read in this call, held from 65536 to 16777216 (default 1048576); from: object, optional, the resume of an earlier answer, to go on from there; suggestions: whole number, optional, from 0 to 20. It is how many suggestions each finding carries (default 5) | query |
| `spelling.check_text` | Check Text Spelling | Review > Proofing |  | text: text, the text to check, at most 1000000 characters; language: text, optional, the language of all of the text, a tag such as en-US (default the drawing's language); spans: array of objects {start, end, language}, optional. Stretches of characters and their languages, ascending and apart, at most 256, not with language; suggestions: whole number, optional, from 0 to 20, how many suggestions each finding carries (default 5) | query |
| `spelling.delete` | Delete Repeated Word | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; nth: whole number, optional. Which of the shapes of that id on the page, counted from 0 (default 0); start: whole number. The first character of the repeated word; end: whole number, the character after it; word: text, the word expected there | edit |
| `spelling.delete_all` | Delete All Repeated Words | Review > Proofing |  | word: text, the word whose every repeat is deleted; resume: object, optional. A position of spelling.next to go on from, which the answer gives moved to where the text has it after the change; until: object, optional, where the walk ends, moved the same way | edit |
| `spelling.ignore` | Ignore | Review > Proofing |  | page: whole number, optional. The id of the shape's page (default: the first page holding the shape); id: whole number, the shape; nth: whole number, optional. Which of the shapes of that id on the page, counted from 0 (default 0); start: whole number. The first character of the word, counted as shape.set_text counts; end: whole number, the character after it; word: text, the word expected there, refused when it is no misspelled or repeated word. The check does not stop at that place again, and an open editor does not mark it, until the drawing is closed or another is opened. A change of the word or of the text just round it makes it a finding again. Nothing is saved and it is no undo step | edit |
| `spelling.ignore_all` | Ignore All | Review > Proofing |  | word: text, the word left alone until another drawing is made or opened | edit |
| `spelling.ignored` | Show Ignored Words | Review > Proofing |  | none | query |
| `spelling.next` | Find Next Spelling | Review > Proofing |  | from: object, optional, where to go on from, as an earlier answer's resume: {page, id, at, nth, page_index, wrapped}. In it page and id are whole numbers and at counts characters of the shape's text, and none starts at the first shape of the first page; until: object, optional. Where the walk ends, as an earlier answer gave it in until, none being from; budget: whole number, optional. Bytes of text read in this call, held from 65536 to 16777216 (default 1048576); suggestions: whole number, optional, from 0 to 20, how many suggestions the finding carries (default 5) | query |
| `spelling.suggest` | Suggest Spellings | Review > Proofing |  | word: text, the word; language: text, optional, its language (default the drawing's language); max: whole number, optional, from 0 to 20, how many suggestions (default 5) | query |
| `text.autocorrect` | AutoCorrect | Insert > Text |  | id: whole number, the shape; changes: array. Entries of {start, end, text}, at most 256, counted in the characters of the text before the change, in order and apart (two may touch); superscript: array, optional. Entries [start, end] of the characters to raise, counted in the text as it is after the changes; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.block` | Show Text Block | Home > Tools |  | id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape) | query |
| `text.block_move` | Move Text Block | Home > Tools |  | id: whole number, the shape; dx: number, inches to the right on the page; dy: number, inches up on the page; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.block_resize` | Resize Text Block | Home > Tools |  | id: whole number, the shape; x: number, inches from the page's left edge to the corner of the block that is at (0, 0) of the block's own frame. The corners are listed in that order by text.block, the first being it; y: number, inches from the page's bottom edge to that same corner; width: number, more than 0. The block's size along its own x axis in inches; height: number, more than 0, along its own y axis; page: whole number, optional, the id of the page (default: the first page with the shape) | edit |
| `text.block_rotate` | Rotate Text Block | Home > Tools |  | id: whole number, the shape; angle: number, optional, degrees counterclockwise, the angle TxtAngle is set to (give angle or by, not both); by: number, optional, degrees counterclockwise on the page that the block turns about its pin. A shape that is mirrored on the page changes TxtAngle the other way, so the text turns as asked; page: whole number, optional, the id of the page (default: the first page with the shape); label: text, optional. The name of the undo step (default Rotate text block) | edit |
| `text.box` | Text Box | Insert > Text |  | page: whole number, the id of the page; x: number. Where the box's centre goes, in inches from the page's left edge; y: number, where the box's centre goes, in inches from the page's bottom edge; width: number, optional, more than 0. The box's width in inches (default 1, or 0.3194 for a vertical box); height: number, optional, more than 0, the box's height in inches (default 0.25, or 2.1111 for a vertical box); text: text, optional. What the box says (default nothing); vertical: boolean, optional, true for a vertical text box, whose words run down it (`TextDirection` 1, default false); formats: array, optional. Entries of {start, end} and the letter keys of text.format, as shape.set_text takes them, at most 256, each formatting the characters from start up to end of the text; paragraph_formats: array, optional. Entries of {start, end} and the paragraph keys of text.format, as shape.set_text takes them, at most 256, each formatting the paragraphs those characters are in, after formats; box_formats: array, optional. Entries of the keys of text.format but ids, page, start, end and label, at most 256, each given to all the text of the box, one after the other, before formats | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `autocorrect.entries` | `{language, entries: [{typed, replacement, own}], count, languages: [{tag, name}], list_error?}`: the replacement list of the primary language (`en` for `en-US`), sorted by the typed text. `languages` are those with a list (English, and each with a file) and the drawing's, by primary subtag, with English names. `own` is true for a row that differs from DiaCraft's list. With no file it is DiaCraft's list, and so it is with a file that cannot be read, which `list_error` explains ([AutoCorrect](#autocorrect)) |
| `autocorrect.exceptions` | `{initial_caps, first_letter, own: {initial_caps, first_letter}, changed, saved, save_error?}`: both exception lists as AutoCorrect reads them, and the person's own entries. `add` and `remove` change the list named. An entry DiaCraft carries cannot be removed ([AutoCorrect](#autocorrect)) |
| `autocorrect.options` | The ten switches, `changed` (the names of those the call changed), `saved` and `save_error?` ([AutoCorrect](#autocorrect)) |
| `autocorrect.remove_entry` | `{language, typed, changed, saved, save_error?}`: deletes the row with this typed text ([AutoCorrect](#autocorrect)) |
| `autocorrect.set_entry` | `{language, typed, replacement, changed, saved, save_error?}`: adds a row, or changes what its typed text becomes ([AutoCorrect](#autocorrect)) |
| `dictionary.add_word` | `{dictionary, word, changed, saved, save_error?}`: adds the word to the dictionary named, or to the default one. The first Add makes `Custom.dic`. A person's setting, never written into a drawing ([Spelling](#spelling)) |
| `dictionary.attach` | `{dictionary, changed, dictionaries, saved, save_error?}`: copies a word list in as a dictionary of the person's ([Spelling](#spelling)) |
| `dictionary.clear` | `{dictionary, changed, dictionaries, saved, save_error?}`: removes every word of the dictionary ([Spelling](#spelling)) |
| `dictionary.detach` | `{dictionary, changed, dictionaries, saved, save_error?}`: takes the dictionary off the list, and its file stays ([Spelling](#spelling)) |
| `dictionary.list` | An array of `{name, file, language, default, words}`, one for each of the person's dictionaries ([Spelling](#spelling)) |
| `dictionary.new` | `{dictionary, changed, dictionaries, saved, save_error?}`: makes an empty dictionary, for all languages or one ([Spelling](#spelling)) |
| `dictionary.remove_word` | `{dictionary, word, changed, saved, save_error?}`: takes the word out of the dictionary ([Spelling](#spelling)) |
| `dictionary.set_default` | `{dictionary, changed, dictionaries, saved, save_error?}`: makes the dictionary the one Add writes to ([Spelling](#spelling)) |
| `dictionary.set_language` | `{dictionary, changed, dictionaries, saved, save_error?}`: ties the dictionary to all languages or to one. A dictionary tied to `en` serves `en-US` and `en-GB` ([Spelling](#spelling)) |
| `dictionary.words` | `{dictionary, words, skipped}`: the words of the dictionary ([Spelling](#spelling)) |
| `document.language` | `{language, name, core}`: sets the drawing's language, `DocLangID` and the core properties' language together ([Language of text](#language-of-text)) |
| `edit.find` | `{matches: [{page, id, place, row?, start, end, shape_name?, context}], truncated, wrapped, shapes, unread}`: Find, in document order, from the place `after` names and going round to the start of the scope. `unread` counts the sections of rows too long to search, here and in `edit.replace`. A query: not journaled, no undo step ([Find and Replace](#find-and-replace)) |
| `edit.replace` | `{replaced, shapes, pages, skipped: [{page, id, place, row?, start, end, why}], skipped_total, locked, text_locked, unread, next?}`: one undo step named `Replace`, for Replace All and for one match, with `next` to go on from. A match the command may not replace is left and listed. So is every match on a locked layer or in a locked text, counted in `locked` or `text_locked`. It fails when locks keep every match and none is replaced ([Find and Replace](#find-and-replace)) |
| `language.add_dictionary` | `{added: [{name, language}], folder, kept}`: copies a Hunspell pair into the person's folder, or keeps it for the visit in the browser ([Spelling](#spelling)) |
| `language.at` | `{scope, language, name, mixed?, first, no_proofing, document}`: the language at the caret, of a range, of shapes or of the drawing ([Language of text](#language-of-text)) |
| `language.dictionaries` | `{folders: {person, shipped}, dictionaries, loaded, memory, checked: {shapes, bytes, cache_hits}}`: the folders, the dictionaries found and those loaded ([Spelling](#spelling)) |
| `language.editing` | `{editing: [{tag, name}], preferred, changed}`: the person's editing languages, replaced when `languages` is given ([Language of text](#language-of-text)) |
| `language.kinds` | `{asian, complex, rtl}`: the kinds of text the drawing holds ([Language of text](#language-of-text)) |
| `language.list` | `{preferred, languages: [{tag, name, editing, in_document, proofing, source}]}`, the person's editing languages first ([Language of text](#language-of-text)) |
| `language.remove_dictionary` | `{language, removed}`: removes a dictionary the person added ([Spelling](#spelling)) |
| `proofing.options` | The seven options (`check_as_you_type`, `hide_errors`, `ignore_uppercase`, `ignore_numbers`, `ignore_internet`, `flag_repeated`, `main_dictionary_only`), with `changed` listing those changed, and `saved` and `save_error?` ([Spelling](#spelling)) |
| `spelling.change` | `{changed, page, id, start, end}`: replaces the word expected at `start` to `end`, in one undo step ([Spelling](#spelling)) |
| `spelling.change_all` | `{occurrences, shapes, locked, says?}`, with `resume` and `until` moved: changes every whole word that is `word`, in any case, in one undo step ([Spelling](#spelling)) |
| `spelling.check` | `{findings, unchecked, more, resume, cut}`: lists the findings of the shapes, the page or the drawing ([Spelling](#spelling)) |
| `spelling.check_text` | `{findings: [{start, end, word, language, kind, suggestions}], unchecked, cut}`: checks a program's text before the program writes it ([Spelling](#spelling)) |
| `spelling.delete` | `{changed, page, id, start, end}`, with `end` equal to `start`: deletes a repeated word with the white space before it, in one undo step ([Spelling](#spelling)) |
| `spelling.delete_all` | `{occurrences, shapes, locked, says?}`, with `resume` and `until` moved: deletes every repeat of the word, in one undo step ([Spelling](#spelling)) |
| `spelling.ignore` | `{page, id, nth, start, end, word, changed}`: passes over one place until another drawing is made or opened. No undo step ([Spelling](#spelling)) |
| `spelling.ignore_all` | `{ignored, changed}`: passes over the word everywhere until another drawing is made or opened ([Spelling](#spelling)) |
| `spelling.ignored` | `{words, places}`: the words and the places ignored ([Spelling](#spelling)) |
| `spelling.next` | `{found, more, done, resume, until, unchecked, cut}`, where `found` is `{page, id, start, end, word, language, kind, nth, suggestions, locked}`: the next finding, and `done` at the end ([Spelling](#spelling)) |
| `spelling.suggest` | `{suggestions, language, ready}`: the suggestions for a word ([Spelling](#spelling)) |
| `text.autocorrect` | `{page, id}`: applies the changes and raises the letters as one step named AutoCorrect ([AutoCorrect](#autocorrect)) |
| `text.block` | `{page, id, corners, pin, width, height, angle, direction}`: where the shape's text block is on the page, in inches. Its `corners` are in the block's own order, (0, 0) first. Its `angle` is `TxtAngle`, and its `direction` the way the text runs, both in degrees ([Text boxes and the text block](#text-boxes-and-the-text-block)) |
| `text.block_move` | `{page, id, changed}`: moves the text block by a distance on the page |
| `text.block_resize` | `{page, id, changed}`: puts the block's corner at (0, 0) of its own frame at `x`, `y`, and sizes it along its own axes |
| `text.block_rotate` | `{page, id, changed}`: sets `TxtAngle`, or turns the block by `by` degrees on the page, counterclockwise |
| `text.box` | `{page, id, width, height, notes?}`, the size in inches: a box of text that is a shape with no master, across or vertical ([Text boxes and the text block](#text-boxes-and-the-text-block)) |

## The text of a shape

A shape's text is kept in parts: the characters, the `cp`, `pp` and `tp` markers that start a run, a paragraph and a tab list, and
the `fld` fields with the text they display. The markers and the rows they name must stay in step, so an edit of the text changes
the characters and nothing else. Typing over `cd` to give `ce` in `<cp IX="0"/>ab<cp IX="1"/>cd<fld IX="0">3</fld>` saves as
`<cp IX="0"/>ab<cp IX="1"/>ce<fld IX="0">3</fld>`.

* **The editable text** of a shape is the characters of the text it shows, the `Chars` parts end to end: its own text, and when it
  holds none its master's (below).
* A field is not in it: a field is not typed over, and its result is the field's. Neither is a marker.
* A **range** `start` to `end` is counted in **characters** (Unicode scalar values, not bytes) of the editable text, from 0. `end` is
  not in the range, and `start == end` is a point where characters are inserted.

**`shape.set_text {id, text, start, end, page?}` replaces the characters of the range with `text`.**

* Both `start` and `end` are given, or neither. `start` is at most `end`, and `end` at most the number of characters. The result is
  at most 100,000 characters.
* A range the text does not have is a `BadParams` error, and changes nothing.
* `text` may be empty: a range taken away. A call that changes nothing (a point and no text) is no undo step.

No specification says what typing does to a run, so this is DiaCraft's own. **A range edit never removes or moves a
marker or a field**, whatever the range covers.

* A range that holds a field leaves it where it is, with the characters of the range gone from before and after it.
* The characters typed join **the run of the first character replaced**.
* At a point they join **the run of the character before it**, so what is typed at the end of a run is that run's, and not the next
  one's. At the start of the text they join the run of the first character.
* A part left with no characters is taken out, and its markers stay. So the next characters typed after the marker are that run's
  own.
* A text with no characters takes them after its leading markers, and ahead of any field. A shape with no text gets one run, as the
  whole-text form makes.
* **No edit of a text takes a line break off the page that it leaves in the text.** Every stretch of characters between two markers
  is drawn, also blanks and line breaks in a stretch of their own. Where a change of the words, a format of a range, a replacement
  or a field leaves a blank and a line break alone between two markers, the `cp` in force is also written again between them. That
  is for a program that takes such a stretch for the indentation of a file.

The last line feed of a text draws nothing and adds no line. It is the mark at the end of the text, which nearly every text
of a `.vsdx` file has. **A text ends behind its last letter for whoever edits it**: the mark is not among the characters that the editor
shows and that a range counts.

* The caret, a click under the words, Select All and `text.insert` or `text.insert_field` with no place all stop before the mark. What
  is put there goes on with the last line, in the format of the letter before it.
* The mark stays through an edit, in its own format. A text of which nothing is left has none.
* A line feed that an edit leaves as the last character starts an empty line, so it gets a mark behind it. This is what Enter at the
  end of a text does.
* The place behind the mark is taken as the one before it, for a program that counts the characters of the file.
* A format given to every letter of a text is given to the mark too.
* `shape.set_text` and `text.box` write the text as it is given. A last line feed in it is the mark.

**Several places at once.** `shape.set_text {id, edits, formats?, page?}` replaces several ranges in one call, and can give letters their
format in the same step, "Set Text".

* `edits` is at most 256 entries `{start, end, text}`, not with `text`, `start` or `end`. Each range counts the characters of the text
  **before the call**, and each follows.
* The ranges stand in order and do not overlap. Two may touch, a point and a range too, but two points at one place are refused.
* `formats` is at most 256 entries `{start, end, ...}` with the letter keys of `text.format`: `font`, `size`, `bold`, `italic`,
  `underline`, `double_underline`, `strike`, `double_strike`, `color`, `case`, `position`, `transparency`, `scale` and
  `spacing`. A key of a paragraph or the block, and `language`, are refused: "`formats` takes the formats of letters, not `align`".
* Each range of `formats` counts the characters of the text **as it is after the change**, and is formatted as `text.format` formats a
  range. Entries that touch and say the same make one run.
* `formats` also goes beside `text`, with or without `start` and `end`, and gives the letters their format after the text is written.
* A shape with `LockFormat` takes no `formats`: the call is refused in the words of `text.format`.
* Whatever is refused, nothing changes, and there is no undo step. A call that changes nothing is none either. The answer is
  `{page, id}`.

**Without `start` and `end`** the command is the whole-text form: `text` is the shape's text, as one run, and the markers and fields go
with the old text.

* The exception is a `text` that is what the shape shows already: its characters, with the results of its fields in place.
* Then nothing is touched, and it is no undo step, as replacing it would only lose the runs and fields of text that did not change.
* Empty text takes the text away.

**The language of written text.** A run with Chinese characters or kana, with no `LangID` of the shape or of its master,
gets one of its own when text is written into it: by `shape.set_text`, by typing or pasting, and by find and replace. It is written in
the undo step of the text, on the `Character` row of the run. The order is the one of [Where a line ends](#the-text-of-a-shape), and a
run that reads as that language already gets none.

In a drawing that came from an `.odg`, the file can state a language for Asian letters beside the one for Latin letters. That
language counts for such a run, along the run's styles and last the default styles. It counts after a kana and after Hangul, and
before the language of the drawing. A Japanese one also says which Japanese a text with kana is in, and a Korean one which
Korean a text with Hangul is in. It is written on the run.

* A range or `edits` gives a language only to the runs that it writes. Kana are looked for in the whole text as it is after the command.
* In the window the language is settled once, when the edit ends.
* A language that someone set stays, whatever the letters are. A language written this way counts as set from then on.
* Opening a file that states no language does the same for the text that it makes: draw.io, Excalidraw, Mermaid, DOT, GraphML, BPMN and XPDL, and
  the names of an organization chart made from a list. A file that states its languages is read as it says.

A shape that holds no `Text` of its own shows its master's: a member of a group master, or a shape of a master with
a label. A shape whose own `Text` is empty shows no text, and the master's plays no part.

* So **taking the text away of a shape that shows its master's text leaves it a `Text` of its own with nothing in it.** That holds for
  `shape.set_text` with an empty `text`, and for a range that covers every character.
* The compartment of a UML Interface whose attributes are set to the empty text shows nothing, and is as tall as its least height. It
  grows and shrinks with the lines, and an empty one is its least.
* A shape that has no master text to show keeps no `Text` for an empty text.
* The empty `Text` is what each file says for it: `<Text/>` in a VSDX file, and an element of the `.diacraft` package.
* In an `.odg` the shape's text is carried in DiaCraft's data. A save of the drawing's own `.odg` carries it too, as a Save As does.
* Edit > Replace with nothing does the same for a text it takes every character out of.
* The window's text box opens on the characters the shape shows, the master's placeholder among them. So a person
  selects it and deletes it there, and the shape is left that empty `Text`.

**A locked text is kept from a program as from a person.** A text is locked when the shape's `LockTextEdit` is on. The
cell may be the shape's own, its master's or its style's, and a formula that works out to 1 locks too. What a program's command does
with it is DiaCraft's own.

* `shape.set_text` with `text` or `edits` is refused, also for the text the shape already has: `the text of shape 4 is locked (its
  LockTextEdit cell is on)`. Nothing changes, and there is no undo step.
* A call of `formats` alone is done. The formats of letters are `LockFormat`'s to bar.
* `edit.replace` leaves the matches in a locked text, and `edit.find` lists them as any other ([Find and Replace](#find-and-replace)).
* A member of a group is judged by its own cell.
* **What writes a text as part of other work does not ask the lock**: a template, an import, an org chart made from a file and a
  stencil's own rules.
* `text.insert`, `text.insert_field` and `callout.fields` are refused as `shape.set_text` is, when characters are only put in
  too, and so is `page.design_title` for a title whose text is locked. The window greys Field and Symbol for such a shape, and
  their tips say why.

**A shape edits the text it shows.** No specification says what an editor opens on for a shape that shows its master's
text, or what typing there does, so this is DiaCraft's own.

* A shape that holds no `Text` of its own shows its master's. So those are the characters the window's text box opens on, with all
  of them selected on F2 or a double click.
* They are the characters a range of `shape.set_text`, `text.insert`, `text.format` and `shape.formatting` counts, and the place a
  `text.insert_field` goes to.
* A UML compartment that has not been typed in is the eighteen characters of `+ attribute : Type`. `shape.set_text {text: "Int",
  start: 14, end: 18}` makes it `+ attribute : Int`.

**Typing edits it as if it were the shape's own.**

* The first change gives the shape a `Text` of its own, made of the master's parts (characters, markers and fields) with the change
  made in them.
* That is one undo step, which gives the inherited text back when it is undone.
* **The markers stay** (holds as for any text), and the rows they name are found by inheritance as they were. So the
  runs the master's text showed (bold, size, colour, alignment) are the runs the shape's own text has. A range of `text.format`
  splits them as it splits any.
* **A change that changes nothing writes nothing.** A point with no text, and a window's text box ended (Escape, Ctrl+Enter or a click
  away) with the characters it opened on, leave the shape with no `Text`. So it goes on inheriting, and they are no undo step.
* Taking every character away leaves the empty `Text`.
* A range past the characters the shape shows is `BadParams`, in the words every range has. A shape that shows no text has none to
  count.
* A shape with a `Text` of its own, empty or not, is edited as ever, and so is one whose master has no text (or only markers) to show.
* This holds for a group as for any shape. The group's label (a master's group shape that has text) and a member's text are each
  edited as the shape's own, and neither touches the other.
* A group that sends typing to the member on top of its stack (`IsTextEditTarget` FALSE) sends it to that member's
  shown text.
* `shape.set_text` without a range is the whole-text form, with the rule of the empty text and the exception for
  text the shape shows already.

**`text` is checked as XML must have it.** The controls other than a line break and a tab, and U+FFFE and U+FFFF, are `BadParams`.
Otherwise a save would fail naming only the page.

**Where a line ends.** The language of the run that holds the character before the place decides it (`Character.LangID`). A run
that states no language has the language of the drawing. With no language at all, the rule of the languages with spaces holds.

A run that holds Chinese characters or kana, with no `LangID` of the shape or of its master, ends its lines by the rule of Japanese
and Chinese. A style that says `en-US` does not change this. The run takes the first of these:

1. the language that a style gives it, when that is Japanese or Chinese;
2. else Japanese, when the text of the shape holds a kana anywhere: Chinese has none;
3. else Korean, when a style gives it Korean or the text of the shape holds a Hangul letter anywhere;
4. else the language of the drawing, when that is Japanese, Chinese or Korean;
5. else Chinese.

A Thai run stays Thai. Hangul alone, and full-width signs and brackets alone, leave the run under the rule of the languages
with spaces. Only the ends of lines follow this: fonts, letter case and spelling keep the language of the run.

* **The languages with spaces** are all but Japanese, Chinese and Thai, so Korean is one. A line ends after a space and before a tab. It also ends
  after a hyphen, a slash, a backslash, an en dash, an em dash or an optional hyphen, and after an en space, an em space or a
  three-per-em space (U+2002 to U+2004). It ends nowhere else: not after a question mark or a closing bracket, not before an opening bracket,
  and not between Chinese characters or Hangul syllables. So a row of them is one word, with the letters and digits that touch it.
* **Japanese and Chinese** add a place between two Chinese or Japanese characters, and between one of them and a word of other letters
  or digits, which stays whole. A line never starts with `、。，．」』）】〉》：；！？々`, and in Japanese never with `・％℃`. A line never
  ends with `「『（【〈《￥`, and in Japanese never with `＄`. The other bracket and half-width forms of these marks, such as `｝` and
  `｡`, count with them.
* **A Thai run** follows the line breaking rules of Unicode. DiaCraft has no Thai dictionary ([Known gaps](../gaps.md), F432).
* A no-break space (U+00A0, U+2007, U+202F) and a word joiner (U+2060, U+FEFF) allow no break on either side. But a line can end
  behind a space that stands before a no-break space. Browsers write a double space as such a pair.
* A word wider than the block is cut at the last letter that fits.

**A tab goes with the word behind it.** A line can end before a tab, also between two tabs, and never straight after one. When the
tab and the word do not fit, both go to the next line, and the tab leads there to the first stop. When they do not fit on a line of
their own, they are cut like any word that is too wide, and a tab with no room for one letter behind it stands alone on its line.

* A custom stop past the right edge of the text is not used. The tab goes to the next default stop.
* A centred or decimal stop moves its text left rather than past the right edge.
* Where the text behind a centred, right or decimal stop is wider than the room between the words before the tab and the right
  edge, the line ends before the tab.

A Thai run and a label opened from draw.io keep other places: no line ends straight after a tab there, and none is added before it.

`TEXTWIDTH` and `TEXTHEIGHT` with a limit, and the caret, Home and End, follow the lines that are drawn.

Both count every character of a line: the blanks at its end and its break too, the break as one space.

**An optional hyphen (U+00AD)** is a place in a word where a line may end.

* A line that ends there shows a hyphen, which counts to its width and must fit in the block. Anywhere else nothing is drawn.
* With no room for the hyphen, the line ends at an earlier place to break. A word wider than the block has none, and breaks after
  the last letter that fits, with no hyphen even where that is the letter before the U+00AD.
* A character that shows nothing, such as U+200B or a direction mark, takes no line of its own. A space before it at the end of a
  line counts no more than any other space there.

**After the edit** the cells that read the text (`SHAPETEXT(TheText)`, `TEXTWIDTH(TheText)`, `Sheet.4!TheText`) and what reads those
are worked out again, and no other cell.

* For this the text is a cell of the shape called `TheText`, and the calculation follows its readers as it follows those of any cell.
* A text edit is not compared with an earlier document. So a page the calculation cannot compare (two shapes with one `ID` in one
  list) is not worked out whole for it.
* **An instance's inherited cell that calls `SHAPETEXT`** holds, in an opened file, its own row's value or its master's cache.
  This edit works it out, and gives the instance its own cell, `F` `Inh` with the value worked out.

## Editing text in the window

The window's editor holds the characters of the text the shape shows: its own, or its master's when it holds none.

* It draws each field where it stands in the text, and names it under the block as a chip that takes no key and no pointer. The chip
  is the field's result, with "Fields:" before them, and a hover text saying it is not typed over.
* When the edit ends it sends the places that changed, in one command and one undo step. A word corrected as it was typed adds steps.
* The window adds the rules below,
  and two of the File page: [the question about a changed file](file.md) and [the wait while a file is read](file.md).

**The cells of a table.** A table of an `.odg` or `.fodg` drawing is selected as one shape ([tables of a drawing](shapes.md#a-table-of-an-opendocument-drawing)).

* A double click in the table opens the cell under the pointer. So does a click on the selected table followed by typing, F2 or Edit Text.
  Over a cell of the selected table the pointer is the text cursor.
* With no cell chosen, typing on a selected table changes nothing, and the status bar says "Click a cell to type in it."
* Tab keeps the words and opens the next cell, along the rows. Shift+Tab goes back. Covered places are passed over. In the last cell
  Tab leaves the box open, and the status bar says that this is the last cell. Ctrl+Tab still goes to the next view.
* Escape ends the typing and leaves the table selected.
* While a cell is open, the status bar and the box's accessible name say "Table, row 2, column 3".
* Find selects the table of a match in a cell, and names the cell by row and column. With the dialog closed, typing goes to that cell.
* The commands that give a shape a look of its own, such as Fill, Line, Effects, Quick Style and Change Shape, are greyed for a table.

**How an edit is sent.** The editor shows the characters, and shows the fields as something that cannot be edited.

* **Each place that changed is a range of its own.** So the runs and the fields between two places stay as they are.
* The editor follows each change as it is made. The letters behind the cursor are the ones that stayed, so a letter typed among letters
  like it joins the run at the cursor.
* Where the cursor does not tell the place, the change is what stands between the longest common prefix of the two texts and the longest
  common suffix of the rest.
* One place sends `shape.set_text {id, text, start, end}`, and several send `shape.set_text {id, edits}` (holds for each).
  When nothing differs it sends nothing.
* More than 256 places are sent as one range, from the first change to the last.
* When a program has changed the shape's characters while the box was open, one range is sent: what differs between the shape's
  characters and the box's text.
* Ctrl+Z and Ctrl+Y in the box bring an older text back with its places.
* The picture while typing, a copy and the paragraphs are all read from one copy of the drawing, which holds the text as it will be. Of
  each paragraph the editor reads its direction (`Flags`), alignment (`HorzAlign`), and left and right indents in inches, as the renderer
  reads them.

The text box holds the characters only, **the ones the shape shows**: its master's when it holds no text of its own.

* The fields are drawn where they stand in the text, and named under the block, in order, as pieces that cannot be
  typed into. The caret passes over a field.
* What the box sends has the characters that a file cannot hold taken out first: the controls other than a line break and a tab, and
  U+FFFE and U+FFFF. So a paste that carries them does not make the engine refuse the label and lose it.
* The box takes at most 100,000 characters.
* A box that is open on another shape when one more opens is sent first.

**What a person types in a shape's text is put right as it is typed**, by the rules of [AutoCorrect](#autocorrect).

* The box asks for a correction after each character typed at the caret, after Enter, and after each word an input method commits. A paste,
  a cut, an Undo, a Redo and a composition that has not ended correct nothing.
* **Ctrl+Z right after a correction takes back the correction alone.** It gives back what was typed, with the last character, and the box stays
  open. The word is then left as it is until a letter of it changes.
* The raised letters of an ordinal such as `1st` show at once. A shape with `LockFormat` keeps them on the line.
* **When the edit ends, each correction is an undo step of its own**, AutoCorrect, above a Set Text of what was typed up to it. So `teh adn `
  typed in an empty shape gives `The and `, and four Undos leave `The adn `, `The `, `teh ` and no text. What was typed after the last
  correction is a Set Text too.
* An added text box is made with the text as it was typed, and the correction is the step above.
* A correction counts while the letters it made stand as it made them. A letter typed or taken out among them makes the word the person's own,
  and the correction then has no step. A letter typed right behind the word leaves it.
* **The edit is one Set Text** when no correction counts, when a program changed the text while the box was open, and when the steps would
  leave a letter in another format than the box shows. Where a step is refused, what is left goes as one Set Text.
* The last 100 corrections of an edit have steps. What an older one made is sent as typed.
* Only a shape's text is corrected: a dialog, a value of Shape Data, the ShapeSheet, a search box and the name of a page take what is typed.

**Text is edited where the shape shows it**, and DiaCraft keeps its own colours.

* F2 or a double click selects the whole shown label in pale blue. The caret appears after an editing key or a click in the text.
* A line that stands out of the block at a side is part of the text: a click on its letters puts the caret there, and a click beside
  them ends the edit.
* A press on a ribbon tab, on the ribbon or on the Quick Access Toolbar keeps the box open, with its caret and selection. File,
  Comments and Share end the edit, and so does a press on the page.
* Typing a letter on a selected shape replaces the label with that letter. The caret blinks right after it, where the next letter goes.
* Releasing a drag with the Text tool opens an empty box, with the caret blinking on its first line.
* The caret is teal, and the block has a dotted teal outline.
* While the editor is open these are not drawn: the selection's box and its resize and rotation handles, the handles of a connector's
  legs and of a callout's leader, and the AutoConnect arrows.
* **The renderer draws the text** in the shape's faces, sizes, colours, alignment, margins, indents, bullets and line breaks. It draws
  from a copy of the drawing that holds the typed text, so a block sized from its text is that size while typing.
* The renderer splits the page at that label, so shapes in front cover the selection and the live letters, just as they cover the
  committed label.
* The caret, the selection, the keys and an input method's composition are the editor's. Its rows and characters are put where the
  renderer drew them.
* **After the edit ends** the committed text is drawn over its block until the page's next picture arrives. So the first frame after
  Escape, Ctrl+Enter or a click away shows it.
* Letters lighter than the pale blue's reading contrast are drawn dark where they are selected.
* **Not built:** a shape or a block turned on the page is edited upright over its middle, and vertical text (`TextDirection` 1) is
  edited across.

The shape's right-click menu has **Edit Text** between Add Comment and Data. Which texts it refuses is DiaCraft's own.

* **Edit Text** comes after Add Comment in the shape's, a lane's and a phase's right-click menu. It and the window command
  `window.editText {id?}` open the box as F2 and a double click do.
* That is on the shape `id` of the page on view, which is selected, or on the one shape selected.
* The menu's row names the shape right-clicked. So with several selected it opens that one, and selects it alone.
* **They refuse in words**, and the row is quiet, in these cases: nothing or several shapes selected and no `id`, a shape the page on
  view does not have, and a guide, which holds no text.
* They refuse **a text that is locked**: the shape the text goes to has `LockTextEdit` on, as it inherits it. A group whose
  `IsTextEditTarget` is FALSE sends the text to its top member.
* A one-dimensional shape holds text as any other does.
* **A connector's own menu has the row too**, between Add Comment and Data, with the same command, verdict and refusals. The rows of
  that menu are on [the connectors' page](connectors.md).
* On a selection of a connector and another shape, the shape menu's row opens the shape right-clicked, a connector too. The connector
  rows stay last.
* The command has no key of its own: F2 stays the drawing's key.

**A text that is locked opens by no way in.** F2, a double click, typing on the shape selected, the Text tool's click on it and Edit
Text all come to one place. It opens no box, and puts the reason in the status bar.

**F2 and a character typed with several shapes selected** open the text of the first shape selected.

* The others keep their text and leave the selection, as after a double click.
* When the first may not be edited, the status bar says why. Nothing opens, the selection stays, and the second is not tried.
* `window.editText` with no `id` refuses several.

**Escape closes what is open over the text first.** While a menu, a gallery, a list, the card of a folded ribbon group or the mini
toolbar is open, Escape closes that and leaves the box, its words and its caret as they were. The next Escape ends the edit.

The specifications say where a connector's text is (`TxtPinX` and `TxtPinY`), and not where its editor goes, so this
is DiaCraft's own.

* **The box of a one-dimensional shape (a connector or a line) opens centred on its text block**: the box round the block's four
  corners on the page.
* Its middle is the text's place, which on a connector DiaCraft made starts halfway along its line.
* So it sits on the line where the text is drawn, and not at the middle of the box round a route that turns a corner, which is off the
  line.
* It is as wide as the block, held between 96 and 420 points as every box is. So a connector with no text (or a short one, or an
  upright one) has a box to type in.
* The block is read again only when the drawing has changed.
* A shape with two dimensions keeps its box over the shape.

**A right-to-left paragraph is edited right to left, as the drawing shows it.**

* The rows, the alignment, the indents and the line breaks are the renderer's.
* The editor's layout shapes right-to-left runs, puts the rows of a line in visual order, and moves the caret by the screen.
* **Left and Right move the caret one letter to the left and the right on the screen**, whatever the order of the characters in the
  text.
* **Home and End go to the first and the last character of the row, whichever side of it each is on.** The editor takes the two keys
  itself, as the row's edges on the screen differ where a row holds both directions. Ctrl with either is the whole text's.
* The pointer's hit, a drag, and Shift with the arrows select by the screen, in text of both directions. An input method's composition
  is taken as it is in any box.
* The direction each paragraph is read in is the engine's, for **the text as it will be once what was typed is sent**.
* There is one paragraph for each line feed, and one more. Each takes the cells of the run that holds its last character, and typed
  characters join the run the commit gives them. At most 4,096 paragraphs are read.
* The base direction is the cell `Flags`, **never guessed from the first letter**. So the first word of a paragraph turned right to
  left is on the right, whatever it is. Where the paragraphs differ, each takes the direction of its first strong letter.
* Text with no right-to-left paragraph and no right-to-left letter is read left to right.

**Arabic and Hebrew need a face with their letters.** Hack and Ubuntu Light have none.

* So behind the proportional faces one face is added for each script, from the machine's database. It is the face the drawing falls
  back on when it may be taken, else the first of a short list of open families that may be taken, by the checks the interface faces
  pass.
* Where neither gives a face, the script takes the DejaVu Sans every build carries. A browser has no face of the machine.
* These faces serve the window's boxes, such as a page's name, a comment or a search. A shape's open text box draws its letters as the
  drawing does.

**Typing, F2, the Text tool's click and a double click that edits a group's text send it where the group's
`IsTextEditTarget` says.** The double click's part is DiaCraft's own.

* The cell is found by inheritance, and reads TRUE when nothing gives one: the group takes the text itself.
* FALSE sends it to the member on top of the stack, the last in document order that is drawn. A member deleted from its master, or a
  guide, is passed over.
* **The walk goes on through a member that is a group with its own cell FALSE**, at most 8 levels down. A member group with TRUE takes
  the text itself.
* The box opens over that member, and the group stays selected. So typing on a selected class edits its name.
* **A command that names a group writes where typing on that group goes**: `shape.set_text`, `text.insert`, `text.insert_field`,
  `text.field_sample`, `text.format` of a range, `text.autocorrect`, `text.copy` and a paste of text. The answer names the shape asked
  for. A member that is named takes the words itself. A member whose text is locked refuses them, as it refuses typing, and so does
  a locked group that is named.
* **The text block tools act on the block of the words.** `text.block`, `text.block_move`, `text.block_resize`,
  `text.block_rotate`, Rotate Text and the window's Text Block tool show, move, size and turn that member's block, and the answer
  names the shape asked for. The member's `GUARD`, and a locked layer that it is on, refuse as on a shape of its own.
  `text.format` sets margins, vertical alignment and direction on the members, as it does for any group.
* **A member whose words are hidden takes none** (`HideText`, or a `DisplayMode` that draws none of it): the words stand on the group
  around it, and typing opens there.
* **A group that shows words of its own keeps them** while the member that typing would reach shows none. F2, a double click, Edit Text
  and the commands open and change those words. A drawing of an earlier version can hold its words there.
* **A shape is known by its own words, else by those of the member that typing reaches.** Find names that shape, and so do Mermaid,
  Shape Reports, Link Data, the name of a sub-process page and a screen reader.
* The cell is read when the edit begins: a change moves no text that is already there.
* A group with no member that is drawn takes the text itself.
* **A group whose `SelectMode` is 0 has no members in the pointer's scene**, and typing on it still reaches its last member. The box is
  drawn over that member, from the place the engine finds for it, and the member's text is what changes.

Members:

* **A member that is selected on its own is typed into, whatever its group says.**
* **A double click on a member that is selected on its own, with the pointer on it, edits that member**, and so does **the Text tool's
  click on it**. An org chart position's selected `name` member holds `LockTextEdit`, and then refuses it in the lock's words.
* A second click on a selected group selects the member under the pointer.
* **The second click of a double click does not go in to the member under it.** So a double click on a group, selected by the first
  click of the pair or before it, acts on the group, and not on the member that the second click would have picked.
* A click, a pause and a double click edit a member that is not the last.
* The edit is one `shape.set_text` of the member and one undo step. The window state's `editingText` is true while the box is open.

**A double click on a shape whose `EventDblClick` calls `OPENGROUPWIN()` (or its old spelling `_OPENGROUPWIN()`) opens no text box.**
On a group it opens the [window of the group](window.md#the-window-of-a-group).

* The cell is found by inheritance and looked at, never worked out, and the call stands in for the default.
* On a **group** the window opens, or comes to the front when it is open. Nothing in the drawing is changed.
* On a shape that is **no group** nothing opens, and nothing is said.
* A cell that calls anything else, one that does not parse, and a shape with none, are not stopped by this rule.

**A double click on a group that a person or a file made opens no text** where the group's `EventDblClick` says
nothing: it has no cell, or `DEFAULTEVENT()`.

* The double click selects the group. On the empty place between its members it leaves nothing selected.
* With **Members first**, a double click on a member opens the text of that member.
* `OPENTEXTWIN()` (**Edit shape's text**), F2 and typing open the group's text.
* Some groups open their text all the same, because a person writes into them. These are containers, lists, lanes and pools, callouts,
  tables, and borders and titles. So are a shape that a data graphic made a group and every instance of a master of DiaCraft's own
  stencils.

A text box that is open is sent before the window runs any command that changes the document or leaves the drawing
area.

* That is every engine command that is not a query, and the window's `page.select`, `edit.select`, `edit.selectAll`,
  `window.backstage` and `window.tab`.
* It is sent before Save, Save As, `New`, Open, Export, and the close check ask.
* So Undo with a box open takes back the label (one undo step, or its last one where a word was corrected) and not the step before it. A
  page change sends the label to the page it was typed on, and a close finds the drawing changed.
* A query (`document.inspect`) and a view command (zoom, panels, theme, tool) leave the box open.
* Ctrl+N, Ctrl+O, Ctrl+S and Ctrl+Shift+S work from the box. The other shortcuts are the box's: Ctrl+Z in it undoes typing. **In an
  open box where nothing has been typed, Ctrl+Z takes back the drawing's last step.** The box stays open with the text as that step
  left it, or closes when the shape went or its text is locked. A box opens with an undo history of its own.
* The title carries the star while a label has been typed and not sent.

## Text boxes and the text block

These are the commands the window's Text tool and Text Block tool are made from. The reference application was never taken apart:
every rule here that a specification does not give is DiaCraft's own.

**`text.box {page, x, y, width?, height?, text?, vertical?, formats?, box_formats?}` adds a text box centred at (`x`, `y`)**, in paper inches, as
`shape.drop` places a shape.

* Without a size it is **1 inch by 0.25 inch**, the size of the text boxes in files. A drag gives a centre and a size.
* `text` is what `shape.set_text` accepts: the controls other than a line break and a tab, and U+FFFE and U+FFFF, are `BadParams`, and
  it holds at most 100,000 characters.
* `formats` gives characters of `text` their format, as `shape.set_text` takes it. The box and its formats are one undo step.
* `box_formats` gives **all the text of the box** formats: each entry is the keys of `text.format`, the letter formats and the paragraph, block and
  tab ones, and is applied in turn, so two `indent` entries step twice. It goes before `formats`, so a range wins over it. `ids`, `page`, `start`,
  `end` and `label` are refused, and so are an empty entry and more than 256 entries.
* The box goes on top, in one undo step, "Set Text". Its `ID` is above every `ID` the page has held.
* With Auto Size on, a box put past the page's edge grows the page by whole sheets in the same undo step, as `shape.drop` does.
* The block commands do not grow the page. Auto Size is specified for a shape put or moved past the edge, no specification says a text
  block past the edge grows the page, and they move no shape's box.
* A size that is not more than 0, a place or size more than a million drawing units from the origin, and a full page are refused, and
  change nothing.

A vertical box holds `TextDirection` 1. Its size and place are the reference application's, as seen there.

* `text.box {vertical: true}` makes the same box with `TextDirection` 1 of its own, so its words run down it. The columns go from the
  right edge to the left, an East Asian letter upright and the others on their sides.
* Without a size it is **0.3194 inch wide and 2.1111 inches tall**. A size given is kept as given.
* The step is the same, "Set Text".
* A box not asked to be vertical holds no `TextDirection` of its own.
* `x` and `y` are where the centre goes, as for any box. Where a *click* of the vertical tool puts the centre is the window's rule,
  below.

No specification gives a text box's cells, so they are DiaCraft's own. A text box is **a shape with no master**, holding
its own cells.

* The Text tool's grade says it makes "a box of text independent of any shape". Files hold shapes with no master as a matter of
  course, and a master would put a master in every drawing that no stencil holds.
* The cells are those of a shape made from a master: the pose cells, and `LocPinX` and `LocPinY` as the formulas written on
  creation.
* It has the seven text-block cells with the formulas a public page prints (`Width*1`, `Width*0.5` and the rest), and links to the root
  style. So its text is the root's: 12 point, black, in the middle of the block.
* It takes **fill, line and effects**, as the grade says. One `Geometry` section holds a rectangle that fills the box (`NoFill` 0,
  `NoLine` 0).
* The shape holds `FillPattern` 0 and `LinePattern` 0, so it paints nothing until a fill or a line is chosen. Then `shape.format`
  makes the pattern solid.
* It has the Rectangle master's four connection points, so a connector can be glued to it.
* It has no name: `NAME()` answers `Sheet.<id>`.
* It does not grow with its text, on purpose: the reference app's text box keeps its size too. No cell of it reads
  `TEXTHEIGHT` or `TEXTWIDTH`. So text longer than the box wraps to the box's width, and spills out of it, centred and not clipped,
  until a person sizes the box: `shape.resize`, or the Text Block tool's handles.

**A word longer than its text block is cut at the last letter that fits**, unless the shape's words stay whole. They
stay whole in a shape that has the row `User.DiaCraftWrap` with the value 1, its own or its master's.

* The draw.io reader writes the row ([Opening a draw.io file](file.md#opening-a-drawio-file)), and nothing else does. A shape drawn
  in such a drawing has none. No dialog has a switch for it: the ShapeSheet window shows the row, and a value of 1 can be set there.
* With the row, the lines wrap at the width of the block, or at the longest word of the whole text when that is wider. The long word
  stands out of the block: at the right of a paragraph set left, at the left of one set right, and at both sides of a centred one.
* A line then breaks at a space, after a hyphen (one before a digit too, but not after a minus sign), at a soft hyphen, and
  between Chinese or Japanese characters. A slash, a dot, a question mark and an underscore are no places to break, so a web
  address breaks only after its hyphens.
* Thai, Lao, Khmer and Burmese break at any letter, with the row or without, because DiaCraft has no dictionary for them.
* `TEXTWIDTH` and `TEXTHEIGHT` count the lines that are drawn. Any other value of the row, a text and an error are as no row.

**`text.block {id, page?}`** (a query) says where the text block of any shape is.

* `corners` are the four corners of the block on the page, in inches, in the order of the block's own frame: (0, 0), (`width`, 0),
  (`width`, `height`), (0, `height`).
* `pin` is the block's pin on the page, the point it turns about. `width` and `height` are the block's own, in inches.
* `angle` is the cell `TxtAngle`, in degrees. `direction` is the way the text runs on the page, in degrees: `Angle` plus `TxtAngle`, or
  minus it under one flip.
* A cell found nowhere has its default formula's value, so a shape with no text cells has a block the size of the shape.

**The block's frame** is the specification's: subtract the local pin, negate x under `FlipX` and y under `FlipY`, turn by `TxtAngle`,
and add the pin. **A flip mirrors the whole block with the shape.** Count the flips along each axis, the shape's own and those of every
group above it. Along an axis with an odd number, the local pin counts from the other edge of the block: `TxtWidth − TxtLocPinX` for x
and `TxtHeight − TxtLocPinY` for y. So the block lies where it would lie with no flip, mirrored with the shape, and the words are
written from left to right in it. A flip changes none of the seven cells.

The seven cells travel as a set, with no partial case in files.

* A shape with **none** of the seven cells, on itself, its master or a style, is given all seven before the first is changed, with
  the default formulas and their values.
* A shape that has any keeps what it has. An instance whose master holds them holds only the ones it changed.

The tool "moves ... the text area apart from the shape, which then keeps that offset". `text.block_move` moves the
block by a distance on the page.

* The distance is carried into the shape's frame: down through the groups the shape is in, then the shape's turn and flips. `TxtPinX`
  and `TxtPinY` change by it.
* A coordinate that does not change is not written, and keeps its formula. A written one is a value of its own. `BOUND` and
  `SETATREF` keep themselves.
* So the block moves with the shape when the shape moves, and a later resize of the shape leaves a pin that is a value where it was.
* A cell a `GUARD` protects is a `Failed` error, and nothing changes.
* A distance of nothing is no undo step (`changed` false).
* On a group whose words stand on a member, the block is that member's.
* The block of a BPMN event follows its Reposition Text handle (`SETATREF`), so a move or a resize of the block moves the handle
  with it. The handle is not shown; a place written into its cells moves the words after that too.

`text.block_resize` gives the block a size along its own axes, with its corner at (0, 0) of its
own frame at a point of the page, like [a shape's resize](shapes.md).

* `TxtWidth` and `TxtHeight` are written.
* The local pin is worked out again for the size given. A pin at the middle stays at the middle while `TxtLocPinX` is `TxtWidth*0.5`,
  and one that is a value stays where it is.
* `TxtPinX` and `TxtPinY` are the corner carried by the block's turn and the shape's flips. So the corner lands there, whatever the
  shape's angle, flips and `TxtAngle`.
* The shape, `TxtAngle` and the local pin's cells are not written.
* The text wraps to the block's width.
* A block that has the size and the place already is no undo step.

`TxtAngle` gives the angle. `text.block_rotate` turns the block **about its pin**.

* `TxtAngle` sets its orientation.
* `by` is a turn on the page, counterclockwise. The cell changes by it, or by its negative when the shape's picture on the page is a
  mirror image: an odd number of the shape and its groups flipped once. So the text turns as asked, and never mirrors.
* `angle` sets the cell, kept from just over -180 up to 180 degrees, as the rotate rule keeps `Angle`. A
  quarter turn is exact, and whole turns are no turn.
* For a native connector, the handle writes a formula that makes up for the connector's angle. An explicit local turn stores the
  numeric angle.
* In either case a `GUARD`, which files often hold there, is a `Failed` error.
* The Home tab's Rotate Text 90 degrees button is `text.block_rotate` with `by` 90. No desktop page says the direction or the steps it
  takes, so a quarter turn counterclockwise on the page is DiaCraft's own.

**Connectors and labels.** The cells of a connector's label are the cells of any shape's text block, and the commands write them.

* They are worked out again with what reads them, and nothing else is done to the route or glue during the gesture.
* When a native straight or right-angle connector reroutes, a pin that was not moved, or only turned, follows half the total path
  length. On a curved connector it follows half the length of the curve.
* A dragged or resized pin follows its fraction of the total length, and its signed distance across the leg that carries it. As the
  leg changes direction, its left side turns with it. A curve is measured along the route it is drawn through.
* A handle turn (`by`) keeps the directed heading through a move of the target. An explicit local `angle` stays relative to the
  connector's frame.
* These choices survive a native save and reopen.
* Older native drawings can store a moved pin and a local angle without saying which gesture made them. On the first move of a target,
  DiaCraft recovers a movement it can tell from the old path, and treats an explicit numeric angle as local.

The letters of a member of a flipped group are not mirrored, just as a shape's own flip mirrors none. The place
of the text block is. The renderer and these commands count the flips of the groups above a shape with its own, so the block's corners
and `direction` are where the text is drawn.

### The Text tool and the Text Block tool

| Control | Sends |
|---|---|
| Text tool, the edit ends with characters in it | `text.box {page, x, y, text}` and, for a drag, `width` and `height` (all in paper inches, the middle of the box). A click on a shape sends `shape.set_text`, as the Pointer Tool's edit does |
| Text Block tool, a drag released | `text.block_move {id, dx, dy}`, `text.block_resize {id, x, y, width, height}` (the corner at (0, 0) of the block's frame, and its sides along its axes), `text.block_rotate {id, by}`. The block drawn is read from `text.block` |
| Home, Paragraph, Rotate Text | `text.block_rotate {id, by: 90}` for every shape selected (one `command.batch`, one undo step, for several) |

**The Text tool** sends `text.box` with the centre and size of the click (the default size) or of the drag.

* It sends `vertical` when it is the vertical tool (Insert, Text Box, Vertical Text Box).
* It sends `text` when it has the characters. A box sent empty and left empty would be one more shape for the person to delete. The
  box can be opened for typing before it is sent, as the text box of a label is.

**The Text Block tool** reads `text.block` for the four corners and the pin, to draw its rectangle, handles and rotation handle.

* It sends `text.block_move` with the drag's distance, and `text.block_resize` with the corner that stays and the size.
* It sends `text.block_rotate` with `by`, the change of the net angle: `direction` before and after.
* All are sent on release, one undo step each.

**A click of the vertical tool** on bare page does not centre the box on the click. The centre goes 0.1333 inch to the left of it and
0.1333 inch above it, from the place the grid snaps the click to.

* In the reference application, a click at (4, 6) put the pin at (3.8667, 6.1333).
* A drag keeps the size and the place dragged, as for the Text tool.
* The Insert tab's **Text Box** button takes the row last chosen from its arrow.

As in the reference application, the Text Box split button's own part is the row of its menu chosen last.

* Draw Horizontal Text Box turns on the Text tool, and Vertical Text Box turns on the vertical tool, once that row is chosen.
* The button's caption stays Text Box. Its icon, its accessible name and its tip follow the row.
* Only a choice in that menu moves it: not Ctrl+2, not the Home tab's Text button, and not a command.
* The choice is the window's. No cell holds it, it takes no undo step, and a drawing made in the same window keeps it.

No specification says what the vertical tool's click on a shape does.

* It types into that shape as the Text tool does, and leaves the way its text runs alone. The reference application does the same.
* While words are typed, a vertical box shows them across.
* When a selected connector's model block has no area, the Text Block tool accepts a body drag from the laid-out horizontal label. The
  rotation handle and any model resize handles come first.
* The label hit uses its text rows, and the same page transform as the renderer. A competing hit on another shape keeps its normal
  selection.

No specification says whether the tool stays on.

* The Text tool is used up by the box it opens: the Pointer Tool is back while the person types.
* The box is sent when the edit ends with characters in it (Esc, Ctrl+Enter or a click away), so a box left empty is never made.
* A click or a drag places the box on the grid, and Alt turns the grid off.
* While a box the tool opened is open, there is no shape for a command to act on, so the box keeps its formats itself and nothing is sent.
  They go with `text.box` as `box_formats` and `formats`.

The tool "moves, resizes and rotates the text area apart from the shape".

* With the tool on, a click selects a shape (a top-level one) and draws its block. That is the rectangle, the pin it turns about, the
  eight handles of the block's own frame, and a rotation handle above the edge that is the top of the text.
* The shape's own handles are not drawn.
* A drag of the block's body is a move, and the block's middle goes to the grid. A drag of a handle is a resize.
* A drag of the rotation handle is a turn, in the steps of the shape's own rotation handle.
* Each is drawn from a preview while the button is down, and sent once on release.
* The tool stays on until Esc or the Pointer Tool.

## Language of text

Each run of text holds its language in the `LangID` cell of its `Character` row, and a drawing holds a default, `DocLangID`. A run with
no cell takes the drawing's language. An empty value, `x-none`, `zxx` and `none` mean no language.

**The language of runs and shapes** is `text.format {language}`.

* With `start` and `end` it writes the characters of one shape. The runs at the ends of the range are split, and each run made keeps
  the other cells of the run it came from.
* Without a range it writes every run of each shape, and a row that a master gives becomes the shape's own.
* A shape with no text is given row 0, so text typed into it takes the language.
* A program may write `x-none`. One call is one undo step.

**Do not check spelling** is `text.format {no_proofing}`.

* It writes `NoProofing` 1 or 0 on each shape named, as a cell of the shape, and never changes a `LangID`.
* The cell is for the whole shape, so a range names its shape.
* The spelling check leaves such a shape out.

**The drawing's language** is `document.language {language}`.

* It writes `DocLangID` and the core properties' language together, and rewrites no run and no style.
* No language is refused. The same language again is no undo step.

**A drawing a person makes** takes the person's preferred editing language, the first of `[language] editing`, as `DocLangID`, the core
language and the root style's `LangID`.

* This holds for the blank drawing and a sample.
* A drawing made from a template keeps the template's languages, and a template that states none takes the preferred language.
* A run with no profile (`DIACRAFT_NO_PREFS`) makes the blank drawing in `en-US`.
* Nothing else of the person's settings goes into a drawing.

**The editing languages** are the person's own setting (`[language] editing`), the first the preferred one.

* `language.editing {languages}` replaces the list: at least one, at most 32, none twice, never `x-none`. Without `languages` it only
  tells them.
* It is no undo step, and changes no drawing. A program that keeps settings saves what it changed.

**A drawing that states no language** (no `DocLangID` and no core language) is read in the preferred editing language, and in `en-US`
for a program with no profile. The renderer, the formula measure and the queries read it so.

**`language.list`** lists every language of the table, the person's editing languages, and the languages the drawing holds.

* The editing languages come first, then the rest by English name.
* `proofing` is `ready`, `loading`, `missing` or `unreadable`. The `source` of a ready one is `built-in`, `shipped`, `system` or
  `added`.
* The dictionaries of the editing languages and of the drawing are read, and the others are not. No language has neither.
* `filter` keeps the entries whose tag or name holds each of its words, in any order and case (`french canada`, `CA fr`). The
  window's Find a language boxes do the same. `in_document` keeps the drawing's own.

**`language.at`** answers for the caret (`start` equal to `end`: the run before it), a range, the shapes named, or, with no `ids`, the
drawing.

* `language` is a tag, `x-none` or `mixed`.
* `first` is the language of the first run read, which the status bar names.
* `no_proofing` is `true`, `false`, `mixed`, or `null` for the drawing.
* A very long text is read as far as 100,000 runs, and `cut` says so.

**`language.kinds`** tells which groups of controls a received drawing needs.

* `asian` is East Asian text, or a `TextDirection` or `AsianFont` away from its default.
* `complex` is complex-script text, or a `ComplexScriptFont` away from its default.
* `rtl` is right-to-left text, or a paragraph `Flags` away from its default.
* A face that is empty, 0 or the theme's (`THEMEVAL`) is at its default.
* The drawing is read once for each change, up to 1,000,000 characters.

**`LANGUAGE(tag or number)`** in a formula gives the LCID number of the tag, from the same table, in any case. So `LANGUAGE("en-us")`
and `LANGUAGE("en-US")` are 1033. A tag with no number there is `#VALUE!`.

## Spelling

The check reads every shape's text on every page: the foreground pages, then the background pages, shapes back to front, and a group
before its members.

* It reads no master, Shape Data, comment, page name, layer name or cell.
* A shape with `NoProofing`, `HideText` or all its layers hidden is left out.
* A shape with `LockTextEdit`, or on a locked layer, is read and not edited.
* A shape that shows its master's text is read as its own.

**What is flagged.** A word no dictionary of its run's language knows, and a word written twice.

* Words in capitals, words with numbers, and web, mail and file addresses are skipped, unless that is turned off.
* East Asian letters are never checked, except Hangul in a run whose language is Korean. A run whose language is Japanese
  or Chinese has no dictionary, so its Latin words are not flagged either.
* A word over 64 characters is skipped, and a text past a million characters is checked up to there.
* A paragraph over 64 KiB is checked in pieces.
* A field splits the word it stands in.

**Which dictionary checks a run.** The dictionary of its language.

* A Spanish or German region with a dictionary of its own installed is checked by it: `es-AR` by Argentina's list, `es-PH` by the
  Philippines', `de-AT` by Austria's. The downloads carry one for every Spanish country, and for German in Austria and Switzerland.
* A Spanish region without one reads a Latin American list in the Americas and Spain's elsewhere, and a German one reads Germany's.
* A region's own dictionary that cannot be read is said to be `unreadable`. No other region's list stands in for it.
* Adding a word, Ignore and Ignore All work the same for every region, and a dictionary tied to `es` serves `es-AR`.

**Languages with no dictionary.** Their runs are never flagged. The answer names them in `unchecked`. `x-none` runs are not
named.

**`spelling.next {from?, until?, budget?, suggestions?}`** finds the next one.

* A position is `{page, id, at, nth, page_index, wrapped}`. `at` counts characters of the shape's text, as `shape.set_text` does.
* The call reads at most `budget` bytes of text (64 KiB to 16 MiB, 1 MiB by default) and 50,000 shapes, then answers `more`.
* Give `resume` back as `from`, and `until` as `until`. With no `until`, the walk starts afresh, and ends where it began.
* A shape gone from under a position resumes at the start of its page.
* The end answers `done: true`.

**`spelling.check {ids?, page?, max?, budget?, from?, suggestions?}`** lists findings: at most 10,000, and 1,000 a shape. `max` is 1 to
10,000, so a program that goes on from `resume` while `more` is true comes to an end.
**`spelling.check_text {text, language? or spans?, suggestions?}`** proofs a program's text before it writes it, at most 1,000,000
characters. **`spelling.suggest {word, language?, max?}`** suggests.

**Change and Delete** name the word they expect at `start` to `end`. So a text that changed under it is refused, and nothing is
written.

* Where a page holds two shapes of one `ID`, `nth` says which, as the findings give it: 0 (the default) is the first, 1 the next. A
  `nth` past the last is refused. The locks asked are those of that shape.

* Change is one undo step, and so is Delete, which takes a repeated word with the white space before it.
* A shape with `LockTextEdit`, or on a locked layer, refuses both.

**`spelling.change_all {word, to, language?, resume?, until?}`** changes every whole word that is `word`, in any case, in one undo step.

* Each replacement takes the case of what it replaces: all capitals, a first capital, or as given.
* It searches text, so a word in capitals changes too.

**`spelling.delete_all {word, resume?, until?}`** deletes every repeat of the word.

* A `resume` or `until` position of `spelling.next` comes back moved to where the text has it after the change, so a walk goes on from
  the right character.
* Both refuse whole past 65,536 occurrences, 4,096 shapes or 256 MiB of text.
* Shapes on locked layers are left, counted in `locked`, and said in `says`.

**Ignore** (`spelling.ignore {page?, id, nth?, start, end, word}`) passes over one place: a misspelled or repeated word of one shape,
kept with the 24 characters of its paragraph before and after it.

* `spelling.next`, `spelling.check` and an open editor do not stop at it or mark it again, until another drawing is made or opened.
* The place is of the document it is in: a master's window has its own, kept for the master, and they hide nothing in the drawing.
* Text typed next to it, or a different word there, makes it a finding again.
* It is not saved, and is no undo step. It may be asked of a shape locked for text editing. At most 10,000 places are kept.
* `spelling.ignored` counts them in `places`.

**Ignore All** (`spelling.ignore_all {word}`) is the drawing's too, and passes the word everywhere.

**The person's settings**.

* `dictionary.list`, `words`, `add_word`, `remove_word`, `new`, `attach`, `detach`, `set_default`, `set_language` and `clear` keep
  several word lists, one the default. The first Add makes `Custom.dic`.
* A dictionary tied to `en` serves `en-US` and `en-GB`, and one tied to `en-US` only `en-US`.
* `proofing.options` turns `check_as_you_type`, `hide_errors`, `ignore_uppercase`, `ignore_numbers`, `ignore_internet`,
  `flag_repeated` and `main_dictionary_only`. Grammar is not offered.
* Each answer names what changed, and says `saved: false` with `save_error` when it could not be kept.
* A listed dictionary whose file cannot be read, such as a link to a drive that is not there, counts no words. `dictionary.words`,
  `dictionary.remove_word` and `dictionary.clear` refuse it and say why.
* Nothing of them goes into a drawing. A batch refuses each command that changes them.

**Dictionaries.**

* `language.dictionaries` shows the folders, what was found, and what is loaded.
* `language.add_dictionary {aff, dic}` or `{file}` (a `.zip` or `.oxt`) copies a Hunspell pair into the person's folder.
  `language.remove_dictionary {language}` removes one the person added.
* The answer of an add names `added`, the `folder`, and where the dictionary is `kept` (`folder`).
* A program's call reads the files and adds them before it answers. The window reads them beside its thread: the status bar says
  "Adding the dictionary...", and a second one is refused in words until it is in.
* The browser keeps no folder. There the pair is given to the check as bytes, used at once, and kept until the page is closed: `kept`
  is `visit`, and `folder` is null. `language.remove_dictionary` takes out one added in the same visit.
* A run with no settings and no browser has no folder.
* Where automation is kept to folders, both need a write grant for that folder.
* English is built into the desktop programs. The browser version fetches the English dictionaries from its site, and hands them to
  the check.

**The host.** A program gives the session the person's settings, and saves what a command changes: at once, or later from the changes
the session holds.

**The window** marks a misspelled word while its text is edited, and nowhere else.

* It asks for the text as it will be once it is sent, in the languages of its runs. No command is added.
* The check reads about 64 KiB a frame, and never waits for a dictionary.
* The rows of a marked word on the editor's menu run `spelling.suggest`, `spelling.ignore_all` and `dictionary.add_word`. The last two
  leave the editor open.
* A suggestion and Delete Repeated Word change the editor's own text, so they are part of its one `shape.set_text` when the edit ends.
* `proofing.options` `check_as_you_type` false, or `hide_errors` true, turns the marks off.

**The Spelling window** (`window.spelling`, F7; `window.spellingAct`) walks `spelling.next`, and every button sends one command of this
section.

* The shape of a word is open for reading only, with the word selected.
* Change, Delete and Ignore name the shape by `id` and `nth`. A later shape of an `ID` that two shapes of a page hold is shown by its
  page and the word in its line, with no view of it.
* Options opens `window.proofingOptions`, and its Custom Dictionaries button opens `window.customDictionaries`. Both change the person's
  settings only.

## AutoCorrect

AutoCorrect puts right what a person has just typed. The `autocorrect.*` commands keep its settings, a text editor asks the engine for the correction of the character
just typed, and `text.autocorrect` writes a correction as a step. The window does this for a shape's text. No command corrects a text by itself: a
command that sets text keeps it as given.

**The rules**, in the order they act. Each has a switch in `autocorrect.options`, and all are on at first.

| Rule | Switch | What it does |
|---|---|---|
| | `replace_text` | A row of the replacement list of the run's language replaces the text typed |
| | `caps_lock` | `hELLO` becomes `Hello` |
| | `two_initial_capitals` | `TWo` becomes `Two`. The words of the INitial CAps list stay |
| | `day_names` | An English name of a day takes a capital |
| | `sentence_capitals` | The first word of a sentence takes a capital. No sentence ends at an abbreviation of the First Letter list |
| | `smart_quotes` | Straight quotation marks become those of the language, with rules for feet and inches, contractions, abbreviated years and the thousands separator |
| | `fractions` | In American English, `1/4`, `1/2` and `3/4` become one character each |
| | `ordinals` | In English, the letters of an ordinal such as `1st` are raised |
| | `dashes` | Two hyphens between spaces become an en dash |
| | `arrows_and_faces` | `-->`, `:)` and the like become arrows and faces |

**Where nothing is corrected.**

* With every switch off.
* In a shape with `NoProofing`.
* In a run of no language (`x-none`).
* Inside a hyperlink.
* In a text a program gives, such as `shape.set_text`.

**The lists and files.**

* One replacement list for each primary language: `proofing/autocorrect/<language>.tsv` in the settings folder, or the browser's storage. A row is `typed<TAB>replacement`,
  with `\t`, `\n` and `\\` as escapes.
* With no file, English has DiaCraft's list and every other language an empty one. The first change writes the whole list, so a row deleted stays deleted.
* A list holds at most 10,000 rows. Typed text is at most 64 characters, a replacement at most 1,024, a file at most 1 MiB, and there are at most 64 lists.
* A change is made to the file as it is then, under its lock, so the changes of two programs are both kept.
* A file that cannot be read is told in the answer and in the log. DiaCraft's list is used, and the file is not written over.
* The switches and the person's exceptions are in `config.toml` (`[autocorrect]`). The exceptions are added to DiaCraft's, at most 1,000 in each list, and each has no space.

**Settings.** The `autocorrect.*` commands are the person's settings: they write nothing into a drawing and make no undo step. A change answers `saved`, and `save_error`
when it could not be saved, as in a run that keeps no settings (`DIACRAFT_NO_PREFS`). Each command that changes them is refused inside a batch. In the window, AutoCorrect
Options (`window.autoCorrectOptions`, [Language and proofing](window.md#language-and-proofing)) changes them.

**A correction as a step.** `text.autocorrect` takes `id`, `changes` and, when letters are raised, `superscript` and `page`.

* `changes` is a list of `{start, end, text}` that stand in order and apart, counted in the characters of the text before the change.
* `superscript` is a list of `[start, end]`, counted in the text as it is after the changes.
* The whole is one undo step named **AutoCorrect**. Undo gives back every character and format.
* A shape with `LockTextEdit` takes no change, and one with `LockFormat` no raised letters.

## Find and Replace

`edit.find` and `edit.replace` are Home > Editing > Find > Find... and Replace.... The window's two dialogs run them (`window.find`). A
program calls them straight, and neither opens a dialog.

**What matches.** `what` is literal text of 1 to 1,024 characters, with four special characters, the ones the Special list
names.

* `^t` is a tab, and `^l` a manual line break (U+2028). A line feed ends a paragraph, and is an ordinary character here.
* `^-` is an optional hyphen (U+00AD), and `^?` any one character.
* `^^` is a caret. A caret before any other character is a caret.
* **The spelling of the four is DiaCraft's own**: the specification names the characters, and not what is typed for them.
* A match is a run of characters of the text that equals the pattern one for one, after the folding below. Matches never overlap.
* **Match case** compares the characters as stored, whatever caps formatting shows. Without it a character equals its lower case,
  when that is a single character.
* **Match character width**, when clear, makes a full-width and a half-width form of a character the same: the pairs of U+FF00 to
  U+FFEF that the Unicode Character Database marks `<wide>` or `<narrow>`. The ideographic space (U+3000) is the space.
* With it clear, a half-width Katakana letter and the half-width sound mark after it (`ﾞ` or `ﾟ`) are **one character**: `ｶﾞ` is `ガ`,
  and `ﾊﾟ` is `パ`. So `カ` finds neither `ガ` nor `ｶﾞ`, `^?` stands for the two, and no match begins or ends between them.
* The voiced mark goes with `ｶ` to `ﾄ`, `ﾊ` to `ﾎ`, `ｳ`, `ﾜ` and `ｦ`, and the semi-voiced mark with `ﾊ` to `ﾎ`. A mark after any
  other character is `゛` or `゜`.
* **Match Kana type**, when clear, makes Hiragana and Katakana the same: U+3041 to U+3096 and the iteration marks `ゝ` and `ゞ` are the
  Katakana 0x60 further on. Small letters stay apart from large ones.
* The width is folded first, then the Kana, then the case, each only when its box is clear. So with the case matched and the width
  not, `Ａ` is `A` and not `a`.
* **A search that names neither box takes the two widths, and Hiragana and Katakana, as the same.**
* `start` and `end` count the characters of the text as it is kept, so a match can be longer or shorter than what was typed. Replace
  writes the replacement as typed, in its own width and Kana.
* A search that goes on from a place between a letter and its mark goes on after the mark.
* The special characters are typed with the ASCII caret.
* **Whole words** needs a match not to touch a word character (a letter, a digit or `_`) on either side, as the text keeps them. So
  `for` is in `for`, and not in `forest`.

**Where it looks.** `in` is any of `text`, `shape_data`, `shape_name` and `user_cell`: Shape text, Shape data, Shape name and
User-defined cell. It is **`["text"]` by default**, which is DiaCraft's own.

* *Shape text* is what the shape's text block shows, a field's result in place: a date field is found by its date.
* **A shape with no `Text` of its own shows its master shape's**, an instance and a member of
  one alike. So a label that a stencil's master gives is found on every shape that shows it, once for each.
* `start` and `end` count the characters of that text. A shape with an empty `Text` of its own shows none.
* A master is not searched: what is found is what a shape of a page shows.
* Text that `HideText` hides is still the shape's text, and is searched and replaced, as it is copied.
* *Shape name* is the shape's `Name`, or its `NameU` with no `Name`.
* *Shape data* and *user cell* are the `Value` cell of each row of the `Property` and `User` sections, as the shape and its master
  together have it. The labels are not searched. So a row the master gives is found on each instance.
* A cell is a place when it holds text, and a number is found as its text.
* A cell a formula works out is searched by its saved value, and, with no value saved, by what the formula works out to. The formula's
  own words are not searched, and a formula that gives nothing is no place.
* A match is told by its **place** (`text`, `shape_data`, `shape_name`, `user_cell`), its `row` for the last two, and `start` and `end`
  in characters of the text the place shows. It gives the shape's name, and a `context` of twenty characters either side, made safe to
  show.
* A match in the words of a member that a group sends typing to gives the group's name, and the window selects the group.
* A shape that is a guide, or is deleted from its master, is not searched.
* **A section of rows with more than 20,000 rows in a shape is not read.** Its rows are charged, and the answer's `unread` counts such
  sections, so nothing is dropped without being said.

**Scope, order and Find Next.** `scope` is one of three:

* `selection`: the shapes in `ids` on `page`, and every member of a group among them;
* `page`: the page named, else the first that holds all of `ids`, else the first;
* `all`: every page, in the document's order.

The order is document order: pages in the order they are numbered (the foreground pages, then the background
pages). On a page a group comes before its members, and in a shape its name, its text, its shape data rows and its user rows.

* **`after: {page, id, place, row, offset}`** starts the list at the first match after the characters before `offset` in that place.
* **`wrap`** (true by default) goes on from the start of the scope up to the place when the end is reached (`wrapped`).
* Find Next is `after` the end of the last match, with a `limit` of 1.
* A place whose shape is not in the scope is no place: the list starts at the start.
* `limit` is 1 to 10,000 (100 by default), and `truncated` says there are more.
* `edit.find` is a query: it is not journaled, and changes nothing.

**Replace.** `edit.replace` replaces every match of the scope, or with **`at: {page, id, place, row, start, end}`** only that
one, which must still be a match. The error says so in words, and changes nothing.

* It is **one undo step** (named `Replace`), and none when nothing changed.
* A text is rewritten in **one pass** over its parts. The characters outside the matches stay in their runs, and the text replacing a
  match joins the run of the match's first character.
* A match across runs takes the characters of the later runs out of them, and every marker and field stays.
* **A shape that shows its master's text takes it as its own** when a match in it is replaced. That is a `Text` made of
  the master's parts with the change in them, which the same undo takes back.
* The master, and the other shapes that show its text, are not written. A shape with nothing replaced (no match, only matches that
  are left, or a locked layer) goes on showing the master's.
* With no part left, it holds an empty `Text` of its own.
* The ODF data of the text goes with it, as `shape.set_text`'s range does.
* A name's `Name` (and `NameU` when it was the same) takes the name replaced into it, checked as `shape.rename` checks one
  ([Names](shapes.md#names-and-the-drawing-explorer)). It is a rename: a formula or a link that read the shape by its name reads it by
  `Sheet.<ID>`, and a formula that reads its name (`NAME()`) is worked out again.
* A cell is rewritten as it is kept: a quoted-string formula stays one with the string replaced in it, and a constant stays a constant.

**A match is left, and listed with why in `skipped`** (the first 100; `skipped_total` is exact), when:

* it touches what a field shows, its cell is worked out by a formula, or a `GUARD` protects its cell;
* the result is not allowed there. That is an empty name, a control character or a name past 255 characters. It is also a name
  another shape of its level holds or that reads as `Sheet.<number>` of another shape, or a constant cell of text that would read as
  a number;
* the text would be more than 100,000 characters and longer than it was. A shorter text is always allowed, and the text of the whole
  replacement is within its budget.

What reads a changed text or cell (`SHAPETEXT(TheText)`, a reference to a user cell) is worked out again for the page, once. The text of
`with` is checked as the text of a shape is (no control character but a tab and a line feed), and may be empty.

* The Replace dialog replaces **shape text** alone, as the dialog lists no place. The command takes all four.
* **A shape on a locked layer is passed over**. Every match of it is left, with the reason that its shape is on
  a locked layer, and counted in `locked` as well as in `skipped_total`.
* That holds whatever the scope: a page, the drawing, or a selection that holds a group, whose members go each by its own list.
* One match given by `at` on such a shape is refused in words. `edit.find` still finds them.
* The Replace dialog's line tells them apart: `Replaced 1 match. 2 matches on locked layers left.`
* **The matches in a locked text are left too**, and counted in `text_locked` as well as in
  `skipped_total`. The lock is of the text alone: the shape's name, Shape Data and User cells are replaced.
* The dialog's line says `1 match in locked text left.` One match given by `at` in a locked text is refused in the lock's words. The
  dialog stays at that match, so Find Next goes on to the next.
* When locks keep every match left and none is replaced, the command fails.

**The work.** Every search and every replacement is charged to one budget of **2^29 steps** before it is done. Past it, it is
refused in words, with the way out:

```text
the search is too large to finish
```

* A step is charged for each character passed or compared, two for a letter with its mark. A plain text that matches case, width and
  Kana is charged a step for each byte.
* 8 steps are charged for each shape passed, and 400 for each row of shape data, counted over the shape, its master and the styles
  before any is merged.
* One step is charged for each part of a master's text, markers included, for each shape that shows it. One reader of the document
  maps each master once for a search or a replacement, however many shapes ask.
* So a pattern and a text made to be slow (a thousand characters of `a` and a `b`, against ten megabytes of `a`) cost what they are
  charged, and no more.
* A listing is at most 10,000 matches, and a Replace All at most 1,000,000. Every match counts, those that are left as well as those
  replaced.
* The contexts of a long text's matches are made in one pass over it.

**A replacement writes at most 64 MiB of text in all.**

* Each text, name and cell is held to a text's longest, 100,000 characters, which is no cap on the drawing: 76,000 shapes by a long
  `with` is 76,000 times that.
* The process's memory budget is judged after the edit has made its copy. So the plan charges the bytes of every text it will make
  **before it makes it**, and is refused in words past the budget, with nothing changed.
* The charge is an upper bound: the whole text a match is in, `with` once for each match, and the plan's own. For a text a shape takes
  from its master it adds the list of its parts and the markup a part keeps.
* `with` is at most 100,000 characters, a text's longest.
* A walk goes no deeper than the model allows, and visits at most a page's cap of shapes.
* The budget includes the text parts and kept markup copied for each changed shape. If they exceed the budget, the drawing stays as it
  was: try replacing in a selection, or on one page.

**The dialogs.** Home > Editing > Find has **Find...** and **Replace...**.

* Ctrl+F is Find, which is DiaCraft's own: the specification names no key for Find. It gives Alt+H, FD, R for Replace, and Ctrl+H is
  Flip Horizontal, so Replace has no key of its own.
* **Both are non-modal**: a floating window over the drawing area that does not shade the window or take its keys and pointer. It has a
  close button, Escape in its box, and `window.find {close: true}` to close it.
* Find what keeps the earlier searches (the button beside it), and Special inserts the four characters.
* The scope is Selection (enabled when shapes are selected), Current page (the default) or All pages.
* The Find dialog has the four places. Both dialogs have, under Options, **Match case**, **Match character width**, **Find whole words
  only** and **Match Kana type**, all clear when the dialog opens. A change of a box forgets the match the dialog is at.
* A **Found in** line says where the match is (the text block, the shape name, the data row or the user-defined cell, with the shape
  and its page), and what a button did or why it could not.
* **Find Next** runs `edit.find` from the match the dialog is at. Then it shows its page (`page.select`), selects its shape
  (`edit.select`), and moves the view to it when it is out of sight.
* **Replace** replaces the match the dialog is at, and goes on to the next. With no match to be at, it finds one first.
* **Replace All** is one `edit.replace`. Enter in Find what is Find Next.
* `window.find` (`mode`, `what`, `with`, `scope`, `in`, `match_case`, `match_width`, `match_kana`, `whole_words`, `action`, `close`)
  opens it, sets its boxes, and does what a button does, for a program. Its state is `find` in the window state.

**Not built.**

* Replacing in names, shape data and user-defined cells is the command's, and not the Replace dialog's.
* The data rows' labels and prompts are not searched. There are no regular expressions: the specification lists none.
* There is no Find in text being edited: a text box that is open is searched as the drawing holds it.
* The master's text of a member that an instance does not list is not searched, as such a member has no `ID` on the page. That is a
  drop of a master of more than 5,000 descendants.
