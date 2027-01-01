# App commands

<!-- generated: commands app -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `app.version` | Version |  |  | none | query |
| `command.batch` | Run Commands Together |  |  | commands: array of {command, params} objects, at most 256, run in order and numbered from 0 in errors; label: text, the name of the one undo step they make (optional, default "Batch") | edit |
| `edit.history` | Show Undo Steps | Edit |  | none | query |
| `edit.redo` | Redo | Edit | `Cmd+Shift+Z` | steps: whole number from 1, optional (default 1). The steps put again, the next one first, each as one Redo puts it. A number larger than the history holds is refused, with nothing changed | edit |
| `edit.undo` | Undo | Edit | `Cmd+Z` | steps: whole number from 1, optional (default 1). The steps taken back, newest first, each as one Undo takes it. A number larger than the history holds is refused, with nothing changed; window: true or false, optional (default false). With true an Undo whose last step is Master Changes opens the master's window again, with the changes in it and its own steps, and makes it the active document. The answer's master_window says which master it is, and whether its window was opened | edit |
| `help.search` | Search Help |  |  | query: text, the words to look for. Each must start a word of a command's label, menu or keywords, or of a help topic. When no command matches so, a word of five letters or more may be one letter from the start of a word (added, left out, changed or swapped with the next, and the first letter stays), and the commands found say `near`. The first 255 characters and 16 words are read; limit: whole number from 1 to 50, optional (default 10). It is the most commands and the most topics answered; topics: true or false, optional (default true), whether to search the help topics too; lang: text, optional, a language tag such as de. The topics are in that language where the help has it (default en, English) | query |
| `help.topic` | Read a Help Topic |  |  | id: text, the id of a topic, as help.topics and help.search answer it; lang: text, optional, a language tag such as de, the language of the topic where the help has it (default en, English) | query |
| `help.topics` | List Help Topics |  |  | none | query |
| `window.settings` | Window Settings | View > Show |  | none | query |
| `window.settings.set` | Show | View > Show |  | rulers: boolean, optional, the rulers show (View, Show, Ruler: ShowRulers of the drawing window); grid: boolean, optional, the grid shows (View, Show, Grid: ShowGrid); guides: boolean, optional, the guides show (View, Show, Guides: ShowGuides); connection_points: boolean, optional. The connection points of the shapes show whatever the tool (View, Visual Aids, Connection Points: ShowConnectionPoints) | edit |
<!-- end generated -->

## Results

| Id | Answer and effect |
|---|---|
| `app.version` | A query that needs no drawing: `{app, version, git, year}`, the program's name `diacraft`, its version, the build line and the year of that build's commit. The build line is `0.2.0` for a build of its tag, `0.2.0-dev+aab1664d` before the tag exists, or `unknown` |
| `command.batch` | `{results}`: each step's answer, in order. The steps are one undo step named `label`, all or nothing. A failed step is named by its number, from 0, and its command. A batch holds no batch, no undo or redo, and no command that opens, makes, saves or exports a drawing |
| `edit.history` | A query: `{undo, redo}`, the names of the steps, the next one first in each ([Several steps](#several-steps)) |
| `edit.redo` | `{label}` or `{label, selected, page}`: puts back the step that Undo took back. It answers the step's name ([Undo step names](#undo-step-names)) and what was selected just after the step. `steps` puts back several ([Several steps](#several-steps)) |
| `edit.undo` | `{label}` or `{label, selected, page}`: takes back the latest step. It answers the step's name and what was selected before the step. `steps` takes back several ([Several steps](#several-steps)). For Master Changes also `master_window` |
| `help.search` | A query: `{commands: [{id, label, menu, shortcut, enabled, disabled_reason?, matched}], topics: [{id, title, summary, url?}]}`, at most `limit` of each ([Help for programs](#help-for-programs)) |
| `help.topic` | A query: `{id, title, summary, markdown, url?, links}`, the body of one topic ([Help for programs](#help-for-programs)) |
| `help.topics` | A query: `[{id, title, section}]`, in the order of the help home. `section` is `null` for a topic no section lists |
| `window.settings` | A query: `{rulers, grid, guides, connection_points, held}`, what the drawing shows, each a boolean. `held` is the flags its windows part holds, each a boolean or `null` where it holds no value. It is `null` when the drawing holds no windows part |
| `window.settings.set` | The settings as `window.settings` gives them. The drawing is changed and unsaved, **no undo step is made** and no revision moves. Nothing changes at all when every value given is what the drawing shows already |

## Undo step names

**What each step of the undo history is called.** A step is named as the reference application names it,
by what the edit did. The Quick Access Toolbar's Undo and Redo show the name. `edit.undo` and `edit.redo` answer it as
`{label}`, with what to select beside it.

- **Drop On Page** is a master dropped: by `shape.drop`, from a stencil file, or as a group a rule builds. So is
  `connector.autoconnect` with a `master`, which drops it and joins it, and with a
  drawn line as `to`.
- **Add Segment** is a path that goes on: `shape.draw` with `continue`, from either vertex.
- **Go To Page** is a change of the page on view that no other step holds.
- **Move Object** is one shape moved by `shape.move`. Several shapes moved, and every move with `keys: true` (which the
  window's arrow keys send), are **Move Objects**.
- **The result chooses** between those and the two list names, after the step is settled: shapes have joined classifiers' lists
  and the lists are laid out. If a shape the command made or moved is in a classifier's list it was not in before,
  the step is **Insert into List**. An item is tied both ways.
- Else, if one of them left a classifier's list it was in, the step is **Remove from List**. Else it keeps the command's
  own name. A container and a lane of a cross-functional flowchart are no classifier's list. A paste or a duplicate whose
  copy joins a list keeps **Paste** or **Duplicate**.

The other names:

| Command | Step name |
|---|---|
| `shape.move_control` | Modify Control |
| `connector.edit_path` | Manual Edit |
| `shape.set_text` | Set Text |
| `text.autocorrect` | AutoCorrect |
| `shape.duplicate` | Duplicate |
| `page.ruler_grid` | Ruler & Grid, a zero moved by hand too |
| `shape.change` | Change Shape |
| `shape.flip` | Flip Shape |
| `connector.reverse_ends` | Swap Ends |
| `connector.style` for `right_angle`, `straight` and `curved`, with `ids` or without | Right-Angle Connector, Straight Connector and Curved Connector |
| `connector.reset` | Reroute Connector |
| `shape.order` to the front or the back | Bring to Front and Send to Back |
| `shape.order` forward or backward | Bring Forward and Send Backward |
| `shape.vertex_move`, `shape.segment_bend` and `shape.arc_eccentricity`, a drag of a mark in the window | Edit Segment |
| `shape.vertex_add` | Add Vertex |
| `shape.vertex_delete` | Delete |
| A page edge dragged with Ctrl: one `command.batch` | Change Page Dimensions |
| `shape.rotate`, with no `label` | Rotate Shape |
| `shape.resize` of one shape | Size Object |
| `shape.resize` of several shapes, with `ids` | Size Objects |
| `shape.place`, `shape.size`, and the Size & Position window's Angle (`shape.rotate` with `label`) | Size & Position 2-D for two-dimensional shapes, Size & Position 1-D for lines and connectors, Size & Position for both |
| `shape.set_end` and `shape.set_length` | Size & Position 1-D |
| `connector.add` | Drop On Page |
| `connector.reconnect` | Size Object |
| `shape.ungroup` | Ungroup |
| `container.add` | Drop Container |
| `shape.draw` with the Freeform tool | Draw Shape, whether the stroke has two ends or is closed |
| `shape.draw` of a shape with two ends | Add 1-D Shape |
| `shape.draw` with the Rectangle and the Ellipse tool | Add Rectangle and Add Oval |
| Any other shape of `shape.draw` | Draw a Shape |
| `shape.run_action` of a behaviour of a master, or of a formula that sets cells | Shape Action. Set to Default Size keeps its own |
| `shapedata.set` | Shape Data |
| `comment.add` and `comment.edit` | Modify Comment Text |
| `swimlane.insert`, and the Swimlane tile dropped on a lane | Insert Swimlane |
| `orgchart.picture_set` | Insert Picture |
| `orgchart.pictures_from_folder` | Insert Picture |
| `orgchart.picture_hide` | Hide Picture or Show Picture |
| `orgchart.picture_delete` | Delete Picture |
| `shape.align` | Align Left, Align Center, Align Right, Align Top, Align Middle or Align Bottom, by `how` |
| `shape.autoalign_space` | Auto Align and Space |
| `shape.set_behavior` and the Behavior dialog's OK | Behavior Properties |
| `shape.protect` and the Protection dialog's OK | Protection Properties |
| `edit.paste` and `edit.paste_external` with the label of Paste Special | Paste Special |
| Ctrl+Page Down and Ctrl+Page Up: `page.select {to}` | Next Page and Previous Page |
| `theme.variant` | Apply Theme Variant |
| `page.orientation` | Page Orientation |
| The Page Setup dialog's OK and Apply: `command.batch` | Page Setup. A page added there keeps `New Page` or `Insert Page` |
| `report.run` with `place` | Report |
| The Language window's OK: `text.format` with `label` | Language |
| `edit.replace` | Replace, for one match and for Replace All |
| `container.lock`, locking and unlocking | Lock Containers |
| `gantt.chart` | Create Gantt Chart |
| `callout.insert` | Drop Callout |
| `insert.picture` | Insert |
| `master.rename`, `master.properties` and `pattern.properties` | Master Properties |
| `master.from_shapes` and `master.copy_to` | Drop On Stencil |
| `master.close` with `update` | Master Changes |
| `pattern.new` | `New Custom Pattern` |
| `pattern.delete` | Clear |
| `format.rotateText` | Rotate Text |
| The Text dialog's OK: `format.text` with `label` | Character Properties, after a change on any tab |
| The Hyperlinks dialog's OK: `hyperlink.set` with `label` | Insert Hyperlinks. `hyperlink.add` is that by itself |
| `shape.format` and `text.format` | The control's name, them: Fill Color, Line Weight, Bold, Align Center and the rest |
| `shape.format` and `shape.gradient` from the Format Shape pane | Fill Effects from its Fill section, and Line Style from its Line section |
| `shape.quick_style` | Apply Quick Styles |
| A paint by the Format Painter: one `command.batch` | Paste Format |
| A drop on another page's tab: `shape.transfer_page` | Move Shapes to Page, and with Ctrl Copy Shapes to Page. The command is DiaCraft's own addition, so its names are DiaCraft's own |

- `format.text`, `hyperlink.set`, `shape.format`, `shape.gradient` and `shape.rotate` take `label`, as `document.next_format`
  does. A label given goes before the name the command would choose.
- These steps keep DiaCraft's own names:
  - Group and `connector.style` with another style ("Connector style");
  - a ShapeSheet cell and the Card Styles gallery;
  - an AutoConnect that names no master (a copy or a join), and a gradient from Home, Fill (Gradient).
- Inside an undo group (`command.batch`) the group's name stands, and its steps' names are not shown.
- An edit that changes nothing is no step and renames no older one. `shape.update_alignment_box` still makes its step when
  every box fits already: the step holds no change, Undo and Redo of it leave the drawing as it is, and it marks nothing unsaved. A batch whose other edits net nothing records no step.

**What an Undo and a Redo select again.** A step keeps two lists of ids, each with its page: what was selected
before the step, and what was selected just after it. An Undo selects the first again, and a Redo the second.

- `edit.undo` of a step that keeps the first list answers `{label, selected, page}`, and so does `edit.redo` of a step that
  keeps the second. `page` is the page that was on view. `selected` is the ids of the list that a shape of that page has after the
  call, in their order, a member of a group and a guide among them. An empty `selected` says that nothing was selected.
- A step that does not keep the list answers `{label}`.
- **The engine has no selection.** A frontend that has one tells it, by `Session::note_selection`, for the step with a given
  number in the history. A number that no step has any more does nothing.
- **Three commands keep the first list themselves**, and no frontend changes it. The step of `shape.delete` and of `edit.cut`
  keeps the ids the command was given. The step of `shape.drop` keeps that nothing was selected. So these three answer in a
  session with no window as well, and there every other Undo and every Redo answers `{label}`.
- A batch is one step, and its lists are of the whole of it. A Delete, a Cut or a drop in it keeps none of its own.
- The history holds the lists with the step, in no file and not in the drawing. It counts four bytes for each id.

In the window:

- **Every step has both lists** (Go To Page holds two empty ones). The window notes what is selected before the outermost command that makes the step, whoever
  sent it: a gesture, a key, the ribbon or a program on the control channel. It notes what is selected after it when the next
  command begins or the frame ends, so a shape that the gesture selects once it is made is in the list.
- A text being typed that a command ends is a step of its own, with lists of its own.
- After an Undo or a Redo that answers `selected`, the window shows that page and selects those shapes and guides, or nothing.
  They take the place of whatever is selected. Then it drops what cannot be selected there, as after any edit: a shape on a
  locked or hidden layer.
- While a gesture with the pointer is under way on that page, the shapes it holds stay selected and it goes on.
- So the Undo of an added page shows the page that was on view, and the Undo of a deleted page shows that page again.
- **A change of the page on view is a step of its own, Go To Page**, when a person makes it and the command made no other step.
  A page tab, the All Pages list, the Drawing Explorer, a link followed and Find on another page make one. So does a comment, an
  issue or a finding that is shown. The first Undo goes back to the page, with nothing selected, and the next takes back the step
  before it. It changes nothing in the drawing, so it does not mark it unsaved, and like any other step it ends the redo steps.
- A command that makes a step makes no Go To Page step: the page is part of its step, also where a second command shows the page.
  A program's command, Undo, Redo, and a change of drawing or of window make none either. Presentation Mode makes none
  while it runs, and one when a person ends it on another page than it began on.
- `edit.undo` of such a step answers `{label: "Go To Page", page, selected: []}`, `page` the one that was on view.
- What a Delete or a Cut itself selects after is unchanged, and a Redo of it selects that.
- An Undo of a step of a stencil or of a master window (`document.run`) does not touch the selection in the drawing.
- An Undo that opens a master's window again selects nothing in that window.

### Several steps

`edit.undo` and `edit.redo` take `steps`, a whole number from 1, and 1 when it is left out.

- The steps are taken newest first, each as one Undo or one Redo takes it. Each stays a step of its own, so that the other
  command takes them back one at a time, or several with its own `steps`.
- A number larger than the history holds is refused, and the words say how many there are. 0 and a number that is not whole are
  refused too. Nothing changes.
- The answer is that of the last step taken: its `label`, and `selected` and `page` where one Undo of that step gives them.
  With `steps` given it has `steps` too.
- The history's limit of bytes holds as for single steps: taking back many large steps may let go of the farthest Redo steps,
  and Redo then says so.
- `edit.history` answers `{undo, redo}`, two lists of names: the undo steps with the newest first, the redo steps with the one
  that Redo puts back first. Each name is the one that the button's tip shows. With nothing done, both are empty.
- A history holds at most 1,000 steps in each direction, or as many as the person chose under **Maximum number of undos**
  (`window.maxUndos`, 0 to 1,000). A smaller number lets the oldest steps go at once. With 0, no step is kept.

## Window settings

What a window shows: the rulers, the grid, the guides and the connection points. They are the View tab's Ruler, Grid and
Guides, and Visual Aids' Connection Points.

**The drawing holds one set of them.** The model holds them as a VSDX file's windows part holds them: the children `ShowRulers`,
`ShowGrid`, `ShowGuides` and `ShowConnectionPoints` of the drawing `Window`. So every save writes them. The boxes of the first
window write through `window.settings.set`.

DiaCraft's own. **Each window of a drawing has its own five boxes:** Ruler, Grid, Guides, Page Breaks and
Connection Points. AutoConnect and the Snap & Glue options stay the drawing's.

- A box turned changes the window in front and no other, also where windows stand side by side. Hidden guides are not selected or
  dragged in that window, and a drag out of its ruler shows its guides.
- The ruler's room in a tile is that tile's own, and the page breaks and connection points of a window behind are painted by its
  own boxes.
- A window opened from another takes the five boxes of that one.
- **The file keeps the boxes of one window**: the drawing's first, the one with the lowest number after the colon. A box turned there
  is written into the drawing, so the drawing is unsaved. A box turned in another window changes nothing in the drawing.
- When the first window is closed, the next one is the first. The closing writes nothing. A box turned in it later writes all its
  boxes as they stand.
- A program's `window.settings.set` and `page_breaks.set` change the drawing, and the first window shows it. The `view.*` commands
  of the boxes turn the window in front.
- The window state's `views` lists each window's `grid`, `rulers`, `guides`, `connectionPoints` and `pageBreaks`. The keys of the
  same names beside it are those of the window in front.
- A [window of a group](window.md#the-window-of-a-group) has Ruler, Grid and Connection Points of its own, and no Guides or Page
  Breaks. It is never the first. While no window of the page is open, a box turned writes nothing, and the next window of the page
  shows what a program set meanwhile.
- A window of the page opened from a window of a group takes its boxes, with the drawing's guides and page breaks.
- With one window, the drawing shows and saves as it did with one set of boxes.

**What a drawing shows when it opens.** A drawing of any format that holds **no windows part** shows what
a blank drawing shows: the rulers, the grid and the guides on, the connection points off. Such a drawing is one that
`file.new` makes, an `.odg` file whose DiaCraft document file gives none, a `.diacraft` file that never had one, or a VSDX
file without one.

- A drawing that holds one shows the flags of its drawing window. That window is the first `Window` marked
  `WindowType="Drawing"`, or `WindowType="1"`, the number of a drawing window. It is the window a page opens from.
- So a file whose only window is of type 1 shows that window's own settings.
- A flag is a child or an attribute: `1` or `true` on, `0` or `false` off.
- Where the drawing window holds no flag, the rulers and the grid are off (a project rule), the guides on and the
  connection points off (DiaCraft's own choice).
- **A part that holds no drawing window holds no settings.** An empty `Windows`, or one whose windows are a stencil's alone
  (which hold no flag), shows what a blank drawing shows, as no part does. No other window stands in for the drawing window.

DiaCraft's own. **Turning a box marks the drawing changed and is no undo step.**

- The drawing is unsaved: a save keeps the setting, the title shows the mark, `file.status` says `dirty`, and closing asks
  before the setting is lost.
- No step is recorded, the redo steps stay and no revision moves. The page's picture and the snap's reads are kept for a
  revision, and no setting is part of them, so nothing is worked out or drawn again for a box turned.
- Ctrl+Z goes on undoing the drawing's edits, and **undo and redo leave the settings alone**. The document they go back to
  or on to is given the windows part the drawing holds at that moment.
- So a grid turned off stays off through an undo of a move made before or after it, and past the start of the history.
- An undo back to the saved drawing is clean only when its settings are the saved ones too. A box turned back is still a
  change until the drawing is saved.
- The command is journaled as any command that ran. It is the choice that never loses a setting that was turned.
- A value the drawing shows already writes nothing, and the drawing stays clean.
- A drawing with no windows part is given a blank drawing's before the flag is set in it. That part has one drawing window,
  for the first page that is not a background page, with `ShowRulers` and `ShowGrid` on, which shows what no part shows.
- A drawing whose file holds a windows part DiaCraft does not read refuses in words: one that is not XML or has another
  root, which is kept as the bytes it is. The window still shows the box turned and says why it is not kept.

(DiaCraft's own, for the settings of View › Visual Aids that are the
document's). **The AutoConnect box (`autoconnect.set`) and the Snap & Glue options (`snap.set`) mark the drawing unsaved
and are no undo step**, as the window's own boxes are.

- The Snap & Glue options are the Snap and Glue switches, the options of `SnapSettings`, `GlueSettings` and
  `SnapExtensions`, and Dynamic Grid. The six snap strengths are not among them: they are your settings, not the drawing's.
- The drawing is changed, so a save keeps them and closing asks. No step is recorded and the redo steps stay. Ctrl+Z goes
  on undoing the drawing's edits.
- **Undo and redo leave them alone.** The document they go back to or on to is given what the drawing holds at that
  moment: the windows part, the `autoconnect` and `snap` children of DiaCraft's data, and the words of `DocumentSettings`.
- So a setting turned stays through the undo of an edit made before or after it, and past the start of the history. An
  undo back to the saved drawing is clean only when its settings are the saved ones too. A setting turned back is still a
  change until the drawing is saved.
- **The revision.** `autoconnect.set` moves none, as nothing a window keeps for a revision is made of it. `snap.set` moves
  it once, because a Snap & Glue option decides which targets the snap reads.
- The window keeps its settings, its reads of the page and its snapped previews for a revision. With no move, a box turned
  would show the old value until the next edit.
- **What stays an undo step:** a shape's own edit and a guide (`guide.add`, `guide.move` and `guide.delete`), as a guide
  is a page shape. So do the line jumps (cells of a page or a connector) and the Reroute settings of a connector (its own
  cells).
- A batch of settings alone records no step, and a batch that fails takes them back with the rest.
- The Snap & Glue dialog's OK sends the same `snap.set`, so it is no undo step either.

**How a setting is written.**

- A flag is set where the window holds it: a child's text, or an attribute. A flag it lacks goes in as a child at its place
  in the order of the windows part, and nothing else of the part changes.
- A part with no drawing window gains the drawing window of a blank drawing's part, and the flag is set in it. That window
  is for the first page that is not a background, with `ShowRulers` and `ShowGrid` on. It comes after the part's own
  windows, with an `ID` of its own and in the part's prefix.
- So only the flag set changes what the drawing shows. A save into the file puts that window in the file's part, and an
  unedited save writes the part as it read it.
- **VSDX.** A save into the file sets the model's flags in the file's windows part when they differ from those it was read
  with. It does so too when a page or master taken out took a window with it. It keeps every other byte of the part's
  content.
- A VSDX file with no windows part is given the model's, with the document's relationship and the content type.
- A drawing whose settings did not change writes the part as it read it. So an unedited save keeps the bytes, and a second
  save is no edit.
- A drawing of no file is written as a drawing `file.new` makes is, with its own windows part: a windows part alone is no
  VSDX package. A drawing window that a page taken out takes with it leaves its flags to a drawing window of their own.
- **`.diacraft`.** The model holds the part, and the file holds the model.
- **`.odg`.** DiaCraft reads no item of `settings.xml` for these settings, `GridIsVisible` among them. So DiaCraft's
  document file holds the windows part whole, as its child `windows` beside `data`. LibreOffice drops that file, and its
  drawing then opens as a blank drawing shows.
- **A flat drawing (`.fodg`) has no such file.** A save of one whose settings were set says that they are not kept.

## Help for programs

Three queries let a script or an agent ask DiaCraft what it can do: `help.search`, `help.topic` and `help.topics`.

- They run with no drawing open, change nothing, are not journaled and are in no menu.
- They answer from the help the program was built with, so they need no network.
- The browser version holds no topics, as it fetches them for its own Help pane. There `help.search` finds commands only,
  and `help.topic` is refused.
- DiaCraft's help is written in English. The translations of a language whose Help is translated (`help` in
  [`i18n/languages.toml`](../../i18n/languages.toml)) are built in beside it.
- **Which commands.** The commands of the engine, queries included, and not the window's own commands: the window's search
  box lists those. A word of the query must start a word of the command's English label, of its menu path, or of its
  keywords in the help.
- **A word with one small typo.** Only when no command matches so, a word of five letters or more also counts when one edit
  makes it the start of a word: one letter added, left out or changed, or two neighbours swapped. Its first letter stays. A
  word with a digit, or with a Chinese or Japanese character, gets no such rule. The topics have none.
- `matched` says how: `label_start` (the label starts with the words), `label` (every word is in the label), `other` (a
  word was in the menu path or a keyword), or `near` (some word was found only with one small typo). The commands come in
  that order, then in the order of `engine.commands`.
- A command that cannot run at that moment is listed with `enabled: false` and the reason.
- **Which topics.** Every word of the query must start a word of the topic's title, headings, keywords, summary or text. A
  match in the title comes first, then a heading, the keywords, the summary and the text. Ties go to the number of matching
  words in the text, and then to the order of the help home.
- **`help.topic`** answers the body of the topic in [Help Markdown](../../help/README.md), without its header. `links` is
  the link targets in it, each once, as written: `topic:id#anchor`, `#anchor`, `ctl:ControlId`, `cmd:command.id`,
  `stencil:id`, `key:Cmd+Z`, or a web address.
- `url` is the topic's page on the website, for a topic that is published there.
- An unknown id is refused in words. The topics `keyboard-shortcuts` and `all-commands` are made by the app on screen and
  have no text here, and the refusal says so.
- **`lang`** chooses a language of the help, such as `de` or `pt-br`. A segment with no translation stays English, and a
  language the help does not hold is answered in English.

## Recalculation

Each command that changes a cell ends by working out **what it changed and what reads it**. It finds the cells that differ
from the document the command began with. Then it works out those and every cell that reads one of them, again and again.
It writes the results under the `Evaluation` origin, so the saved `V` values are right for the renderer and the writer.

- **What reads a cell.** A cell is read by another when its formula names it: `Width`, `Sheet.4!PinX`, `User.Row`.
- It is read too when a formula calls a function that carries a point between frames (`PAR`, `LOC` and the others) and the
  cell is a pose cell of a shape whose frame it carries between. The pose cells are `PinX`, `PinY`, `LocPinX`, `LocPinY`,
  `Angle`, `FlipX` and `FlipY`. This is how `PAR(PNT(Sheet.4!Connections.X1, ...))` follows shape 4.
- A cell is read when a `Connect` row glues its end to a shape, and when it inherits a formula from a master that reads it.
- **A cell that nothing the command changed is read by keeps the value the file saved, byte for byte**, whatever DiaCraft's
  evaluator would give for it. So does a cell that is worked out and comes out as it was. The route is rewritten from the
  ends that came out.
- **A cell passes the change on only if it changed.** The cells that read a cell the command wrote are worked out. The cells
  that read one of those are worked out only if working it out planned a write.
- A reader that comes out as it was, or that DiaCraft cannot work out (a connector end glued by `_WALKGLUE`), ends the
  chain. The width and the pin that read such an end keep the values the file saved. A move that did not change the end does
  not move them a rounding away from them.
- **An edit outside the page** (a style, the theme, a master's formulas) cannot be followed cell by cell. It works out every
  formula cell of the page, **measured from the document the command began with**.
- **Four changes reach no formula by themselves.**
  - A changed drawing order. `LISTORDER`, `CONTAINERSHEETREF` and the other functions of lists and containers are worked out
    with the next edit that changes a cell of the page.
  - A theme cell typed in the ShapeSheet. `theme.apply` works out every formula of the page.
  - A cell named by a text that a formula reads as a number. A change of the text or of the formula works it out.
  - A cell that a master's shape reads, when no shape on a page comes from the master. A change of the formula works it out.
- The cells that the edit changed of the masters the page's instances use are worked out. So an instance that leaves a cell
  to its master reads the changed value through it.
- An instance is given a cell it inherits and does not hold only where the edit changed what the cell works out to on it,
  and the result is not its master's.
- An instance at its master's size keeps no copy of a master's cell. One of another size keeps leaving to its master the
  rows its file left there, except a cell the edit changed to another value than its master's.

DiaCraft's own. **What a command works out again is what it changed and what reads it**, as above.

- No published source says which cells of a drawing from another application a move may rewrite. Rewriting only those
  that the move can have changed leaves the file's own values where nothing changed them.
- The frame functions' reads (`PAR` and the others) and the `Connect` rows are followed as dependencies, because that is
  how a connector follows its shape.
- **A guarded cell.** A cell a `GUARD` protects that a command would write is an error, and nothing changes: a program's
  write is reported to the caller. The exceptions are a label cell, which is left as it is,
  and a move, size or turn that a person or a program asks for, which holds that cell and does the rest.
