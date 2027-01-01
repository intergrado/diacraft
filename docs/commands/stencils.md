# Stencil commands

<!-- generated: commands stencils -->
| Id | Label | Menu | Shortcut | Parameters | Kind |
| --- | --- | --- | --- | --- | --- |
| `document_stencil.set` | Show Document Stencil | Home > Shapes |  | on: true or false, whether the Document Stencil shows with the drawing. It is kept with the drawing in every format and is no undo step: no undo turns it. The answer is {on, held} | edit |
| `document_stencil.settings` | Document Stencil Settings |  |  | none | query |
| `master.add_to_my_shapes` | Add to My Shapes | Home > Shapes |  | stencil: text, optional, the id of the stencil the masters are copied from. It is `document` or left out for the drawing's own masters, a built-in or bundled stencil, an open stencil file, or a stencil open for editing, as shape.drop takes it; masters: array of the masters to copy, 1 to 256. Each is the master's id (a whole number or its text) or its name; to: where they go. It is `favorites` for the stencil called Favorites, made as Favorites.diacraft-stencil the first time, or the name of a file of My Shapes with its type (see stencil.my_shapes). It may also be `{new: name}` for a stencil made with that name, which gets .diacraft-stencil when the name says no type and is refused when the file is there. Every master is added as a copy that is never matched with one the stencil holds, and a name the stencil holds gains .1, .2 and so on. A target that is open for editing keeps the change unsaved, in one undo step named Add to My Shapes. Any other target is read, changed and written at once, and a stencil open from it to read only is listed again. Nothing is changed when any master cannot be copied | edit |
| `master.close` | Close Master Window |  |  | update: true or false, which the call must give. With true the page sheet, shapes and connection points of the window go into the master and the shapes that use it are updated, in one undo step of the drawing named Master Changes. With false the window's changes are dropped and nothing changes. An update that would reach more than 100000 shapes that use the master or change more than 1000000 of their members is refused, and so is one for a master that has gone. Nothing is then changed and the window stays open; document: text, optional, the id of the window to close (master:N, see document.list), the active master window when left out | edit |
| `master.copy_to` | Copy Master | Home > Shapes |  | from: text, the id of the stencil the masters are copied from. It is `document` for the drawing's own masters, a built-in or bundled stencil, a stencil file that is open, or a stencil open for editing, which may be the one copied into; masters: array of the masters to copy. They are 1 to 256, each the master's id (a whole number or its text) or its name as shape.drop takes it; stencil: text, optional, as master.new takes it; at: whole number, optional. The place of the first copy among the stencil's masters counted from 0, past the end is last (default: last). Each copy is added, whatever the stencil holds, and keeps its name where the stencil holds none like it, else the name with a point and its own number. It keeps its BaseID and has a UniqueID of its own when the stencil holds one that starts as it does. One undo step of the drawing named Drop On Stencil. The answer is {stencil, added: [{id, name}], notes} | edit |
| `master.cut` | Cut | Home > Shapes |  | stencil: text, optional, as master.new takes it; masters: array of the masters to cut, 1 to 256, each the master's id (a whole number or its text) or its name. The masters are put on the session's clipboard as stencil.copy puts them, and deleted as master.delete deletes them: the instances of each become plain shapes, and a master that cannot be deleted refuses the call, so that nothing is cut. One undo step of the drawing named Cut. The answer is {stencil, cut: [{id, name}]} | edit |
| `master.delete` | Delete Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose masters go, as master.rename takes it; masters: array of the masters to delete, 1 to 256, each the master's id (a whole number or its text) or its name; by_key: true or false, optional, true when the delete came from the Delete key, which names the step Delete and not Delete Master. Every instance of a master, on any page and in any group, is made a plain shape, where it was and as big, and the master goes. A master is refused, with what uses it, when a style, a page, another master, a data graphic or the document's sheet names it, when a shape names it by USE without being its instance and it is no pattern, and while it is open in a master window. The shapes that name a fill pattern, a line pattern or a line end keep their cells and are drawn with a solid fill or line, or with no line end. So is a call that would change more shapes than an Update may. One master that is refused refuses the call, and nothing changes. One undo step brings back the masters with their ids, and the shapes as they were. The answer is {stencil, deleted: [{id, name}], unlinked}: unlinked is the number of instances made plain | edit |
| `master.edit` | Edit Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is edited. It is `document` or left out for the drawing's own masters (the Document Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master. Opens the master in a master window, a document of its own with the master's shapes on one page, and makes it the active document (see document.list). A master that is open in a window already is made active and no second window is made, and at most 8 windows are open at once. The window is closed with master.close, which says whether the changes go into the master | edit |
| `master.from_shapes` | Add Master | Home > Shapes |  | stencil: text, optional, as master.new takes it; page: whole number. The id of the page the shapes are on, in the document that is active; shapes: array of whole numbers, one or more ids of the shapes, as many as a page holds, each a group with its members; name: text, optional, as master.new takes it. The default is the name of the master the first shape stands for, else Master.n; at: whole number, optional. The place among the stencil's masters counted from 0, past the end is last (default: last). The shapes are copied into one master made for them, plain (a master's shapes name no master). The lower-left corner of their joint box is at the origin of the master's page and the page is the size of that box, and the styles, colours and faces they use are brought into the stencil. A table of an OpenDocument drawing is an ordinary group in the master, and the answer's notes say so. One undo step of the drawing named Drop On Stencil. The answer is {stencil, id, name}, and notes when a table was made an ordinary group; take: true or false, optional (default false). With true the shapes leave the page as shape.delete takes them, in the same undo step, and the answer's taken is what shape.delete answers. A shape that may not be deleted then refuses the call, and nothing is changed. With false the shapes on the page stay as they are | edit |
| `master.icon` | Edit Icon | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master has the icon, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; pixels: array of 32 rows, each an array of 32 colors, each #RRGGBB, #RRGGBBAA or null for a clear pixel. The picture is stored as the master's icon and marked as set by hand, so that an Update of the master window and a save leave it as it is. The same picture as the one stored is no step. One undo step named Edit Icon | edit |
| `master.icon_pixels` | Icon Pixels |  |  | stencil: text, optional, the id of the stencil whose master is read, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; from: text, optional, icon (the default) for the icon stored, scaled to 32 by 32, or shapes for the picture that master.update_icon would draw. The pixels are 32 rows of 32 colors as master.icon takes them, or null where there is no icon that can be read or nothing to draw | query |
| `master.move` | Move Master | Home > Shapes |  | stencil: text, optional, as master.new takes it; masters: array of the masters to move, 1 to 256. Each is the master's id (a whole number or its text) or its name; to: whole number, the place the first of them is put at among the stencil's other masters counted from 0, past the end is last. The masters keep their order in the stencil, whatever order they are named in. A move that changes nothing is no undo step, and a move is one of the drawing named Move Master. The answer is {stencil, moved, changed} | edit |
| `master.new` | New Master | Home > Shapes |  | stencil: text, optional, the id of the stencil that gets the master. It is `document` or left out for the drawing's own masters (the Document Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; name: text, optional, 1 to 255 characters with no control character. No other master of the stencil holds it in any case (default: Master.n, the first of Master.0, Master.1 and so on that no master holds); prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell); icon_size: whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true or false, optional, whether a shape is matched to the master by name. The master has no shapes and a page sheet with the size and the scale of the stencil's page, goes last, and is one undo step of the drawing named `New Master`. The answer is {stencil, id, name} | edit |
| `master.parts` | Master Parts |  |  | none | query |
| `master.paste` | Paste | Home > Shapes |  | stencil: text, optional, as master.new takes it; at: whole number, optional, the place of the first master among the stencil's masters counted from 0, past the end is last (default: last). When every shape on the clipboard is an instance of a master that holds nothing of its own but its place, as stencil.copy leaves them, the masters they stand for are added. That is one for each, in order, as master.copy_to adds them. Any other copy of shapes becomes one master made for it, as master.from_shapes makes it. One undo step of the drawing named Paste. The answer is {stencil, added: [{id, name}]} | edit |
| `master.properties` | Master Properties | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is changed, as master.rename takes it; master: the master's id (a whole number or its text) or its name; name: text, optional. The name it takes, written as master.rename writes it: the answer's taken is true when another master held it; prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell), an empty text for none; icon_size: whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true or false, optional, whether a shape is matched to the master by name. At least one of them is given. One undo step named Master Properties. A master that is open in a master window is refused, as an update would write its page sheet over the changes | edit |
| `master.rename` | Rename Master | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is renamed. It is `document` or left out for the drawing's own masters (the Document Stencil), which are always open for editing. It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master; name: text. The name it takes, 1 to 255 characters with no control character. A name that another master of the stencil holds in any case is no refusal: the master gets it with a point and a number, such as star.1. NameU stays, and a master that has none gets its old name as one. An instance whose own name is the old name, or the old name with a point and digits, takes the new name and keeps the digits, unless another shape of its page holds it. Its NameU stays, and one with none gets its old name. A master that a USE finds by its name is refused when it has another universal name. One undo step named Master Properties. The answer is {stencil, id, name, was, taken}: name is the name given, and taken is true when another master held the name asked for | edit |
| `master.update_icon` | Update Icon | Home > Shapes |  | stencil: text, optional, the id of the stencil whose master is drawn, as master.rename takes it; master: the master's id (a whole number or its text) or its name, as shape.drop takes it, which may be a hidden master. The master is drawn whole, in its proportions, in the middle of a clear ground of 32 by 32, and that is its icon from then on. An icon set by hand with master.icon is drawn over, and an Update of the master window draws the icon again. A master that has nothing to draw, or is too large, is refused. One undo step named Update Icon | edit |
| `master.uses` | Master Uses |  |  | stencil: text, optional, as master.delete takes it; masters: array of masters, as master.delete takes them. The answer is {shapes, others}: the number of instances a delete would make plain, and the words a delete would refuse with, or null when it would go through. It changes nothing | query |
| `pattern.delete` | Delete Pattern |  |  | pattern: the pattern's id (a whole number or its text) or its name. The shapes that use it are not changed: their cells go on naming it, their fills and lines are drawn solid and their line ends are none, until the drawing has a pattern of that name again. It is refused while it is open in a window, and when a style, a page, another master or a data graphic uses it. One undo step named Clear. The answer is {id, name, shapes}: shapes is how many shapes used it | edit |
| `pattern.duplicate` | Duplicate Pattern |  |  | pattern: the pattern's id (a whole number or its text) or its name; name: text, optional, the copy's name, as pattern.new takes it (default: the pattern's name with .1, .2 and so on). The copy is a pattern of its own: a change of one does not change the other. One undo step named Duplicate. The answer is {id, name} | edit |
| `pattern.list` | List Patterns |  |  | stencil: text, optional, the id of an open stencil file whose patterns are listed (default: `document`, the drawing's own); kind: text, optional, fill, line or line_end (default: all three). The answer is {stencil, patterns, total}: at most 1000 patterns in their order, each as stencil.list gives a master, with kind and mode, scaled, name_u (the name shapes know it by), unique_id (another one after every change), empty (true while it has no shape) and built_in (the id of the built-in master it is a copy of, or null). Hidden masters are left out | query |
| `pattern.new` | New Pattern |  |  | kind: text, fill, line or line_end. What the pattern is for; name: text, optional, 1 to 255 characters with no control character. No other master of the drawing holds it in any case (default: Pattern, with .1, .2 and so on where it is taken); mode: text, optional. How it covers. For a fill repeated (the default), centered for one copy in the middle or stretched for one copy as big as the shape. For a line bent (the default) for copies that follow the line, straight for copies that are turned and not bent, once for one copy over the whole line or on_top for copies on a line that is drawn too. For a line end turned (the default) with the line or upright; scaled: true or false, optional, whether it grows and shrinks with the drawing scale of the page (default: false). The pattern has nothing in it until something is drawn in its window (master.edit), and shapes take it with shape.format and pattern_stencil. One undo step named New Custom Pattern. The answer is {id, name, kind, mode, scaled} | edit |
| `pattern.properties` | Pattern Properties |  |  | pattern: the pattern's id (a whole number or its text) or its name; name: text, optional, 1 to 255 characters with no control character. One that another master holds gets a point and a number, as with master.rename. Shapes that have the pattern keep it; kind: text, optional, as pattern.new takes it. It is refused while something uses the pattern; mode: text, optional, as pattern.new takes it for the kind; scaled: true or false, optional, as pattern.new takes it. At least one of them is given. Every shape that has the pattern is drawn anew. A pattern that is open in a window is refused. One undo step named Master Properties. The answer is {id, name, kind, mode, scaled, taken, changed}: taken is true when another master held the name asked for | edit |
| `pattern.uses` | Pattern Uses |  |  | pattern: the pattern's id (a whole number or its text) or its name. The answer is {id, name, kind, mode, scaled, used, shapes}: used says whether anything uses it, and shapes how many shapes do, which pattern.delete leaves with no pattern to draw. It changes nothing | query |
| `stencil.add_quick` | Add to Quick Shapes | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list, built in, bundled (open or closed) or opened from a file; master: text or whole number, the master's id or its name in that stencil; at: whole number, optional. The place in the stencil's Quick Shapes from 0 (the end when it is left out, and a master that is there already is moved to it) | edit |
| `stencil.close` | Close Stencil | Home > Shapes > More Shapes |  | id: text, the id of an open stencil (see stencil.list), a built-in one or a stencil file. It leaves the list, and stencil.open {id} opens a built-in one again; discard: true or false, optional (default false), for a stencil open for editing (stencil.new, stencil.edit). It is refused with unsaved changes unless discard is true, which drops them | edit |
| `stencil.copy` | Copy Master | Home > Shapes |  | masters: array of objects {master, stencil}, the masters to copy, at least one and at most 256. In each, master is the id or name that shape.drop takes, and stencil, which may be left out, the id of the stencil it is in as shape.drop takes it (`document` for the drawing's own masters); page: whole number, optional. The id of the page the copy is made for, whose scale and theme it takes (default: the first page that is not a background). The session's clipboard holds the shapes a drop of each master would make, for edit.paste, and the drawing is not changed | edit |
| `stencil.edit` | Edit Stencil | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil file that is open (see stencil.list), whose file is read again as a document so that a save splices into it. A stencil that comes with DiaCraft is refused (Save As makes a copy you can edit); on: true or false, optional (default true). With false the editing ends, and it is refused while the stencil has unsaved changes, unless discard is true; discard: true or false, optional (default false). With on false it drops the unsaved changes and lists the file as it is | edit |
| `stencil.icon` | Master Icon |  |  | stencil: text, the id of an opened stencil, or of a bundled stencil, open or closed, or `document` for the drawing's own masters; master: the master's id (a whole number or its text) or its name | query |
| `stencil.my_shapes` | My Shapes | Home > Shapes > More Shapes |  | none | query |
| `stencil.new` | New Stencil | Home > Shapes > More Shapes |  | units: text, optional, metric or us: the units of the stencil's page sheet, millimetres or inches (default: those of the system's measurement region). The stencil is empty, open for editing, titled Stencil1, Stencil2 and so on in the session, and listed at once, and it has no file and no unsaved mark until a master is added: save it with stencil.save_as | edit |
| `stencil.open` | Open Stencil | Home > Shapes > More Shapes |  | path: the stencil file to open (.diacraft-stencil, .vssx or .vssm), and not a drawing or a template; id: text, the id of a built-in stencil to open, one of the stable ids stencil.list gives. Its `available` lists those not open, such as uml-class or network, and `stencils` the open ones, such as flowchart, which answer already_open; my_shapes: text, the name of a file of My Shapes with its type, as stencil.my_shapes lists it. It is read through the session's store and saves back through it. Give path or id or my_shapes, and not more than one | edit |
| `stencil.quick` | Quick Shapes | Home > Shapes |  | stencil: text, optional, the id of a stencil in stencil.list, and `quick` or nothing for the Quick Shapes stencil, which gathers the groups of every open stencil; page: whole number, optional. A page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list | query |
| `stencil.remove_quick` | Remove from Quick Shapes | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list; master: text or whole number, the master's id or its name in that stencil, which goes below the divider again | edit |
| `stencil.reset` | Reset Stencil | Home > Shapes |  | stencil: text, the id of a stencil in stencil.list: its Quick Shapes are the stencil's own again | edit |
| `stencil.save` | Save Stencil | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil open for editing (see stencil.list). It is written to its own file, a .vssx or .vssm spliced into the file and a .diacraft-stencil written whole. A stencil that has no file is refused (use stencil.save_as); force: true to save over the file even if something else has changed it on the disk after it was read or last saved (false when left out) | edit |
| `stencil.save_as` | Save Stencil As | Home > Shapes > More Shapes |  | stencil: text, the id of a stencil in stencil.list. One open for editing is written to path, and the file written becomes its file, titled by the file's name. A stencil that comes with DiaCraft or is open to read only is copied: its masters are written to path as a stencil of their own, which takes its place: it is open for editing under the original's title, the original is closed, and the answer's closed is its id. A copy of a stencil that holds more than 4,096 masters a person sees is refused in words, and no file is written; path: where to write it. It is .diacraft-stencil, .vssx or .vssm and no other type; my_shapes: text, instead of path, a name in My Shapes, which gets .diacraft-stencil when it says no type. It is written through the session's store (see stencil.my_shapes) and not to a path of the disk; force: true to save over the file. It does so even if something else has changed it on the disk after it was read or last saved (false when left out) | edit |
| `stencil.search` | Search for Shapes | Home > Shapes > More Shapes |  | text: text, the words to look for, at most 256 characters and 16 different words of at most 64 characters (a word is a run of letters and digits and case does not matter). A word matches a whole word of a master's name or of its search words (a stencil file's `ShapeKeywords`) and never a part of one. When no shape matches so, a word of five letters or more may be one letter from a whole word (added, left out, changed or swapped with the next, while the first letter stays, and not a word with a digit, or in Chinese or Japanese letters), and the answer says `near: true`. Every built-in and bundled stencil, open or not, and every open stencil file is searched (a stencil's own name is not, and no file is read). The answer has one group for each stencil with a match, the groups in the order of the stencils' names and the masters of each in the order of theirs. A master that is hidden is not found. At most 100,000 masters and 16 MiB of names and search words are read (the answer's `complete` says whether the search reached the end), and at most 500 masters are listed (`matches` counts them all, `stencils_left_out` the stencils that got no place); mode: text, optional. It is `all` (the default: a master must have every word, AND) or `any` (one word is enough, OR); page: whole number, optional. A page of the open drawing whose units size a built-in master that has a US and a metric size, as stencil.list | query |
<!-- end generated -->

## Results

| Id | Answer |
| --- | --- |
| `master.add_to_my_shapes` | `{to, title, created, added: [{id, name, from, brought, notes}], open, unsaved}`, and `brought_with: [{id, name}]` for the masters that `USE()` named: the masters copied into Favorites, a stencil of My Shapes or one made for them. A stencil holds at most 4,096 masters, and when one master cannot be copied nothing is added |
| `master.close` | `{document, owner, master, updated}`; with `update` true also `changed`, `instances`, `updated_instances`, `members_added`, `members_removed`, `ends_on_whole_shape` and `ends_unglued`, and `connection_points_not_followed` where some were not, and `icon_kept` where the master's icon could not be drawn again |
| `master.copy_to` | `{stencil, added: [{id, name}], notes}`, and `brought_with: [{id, name}]` for the masters that `USE()` named |
| `master.cut` | `{stencil, cut: [{id, name}]}` |
| `master.delete` | `{stencil, deleted: [{id, name}], unlinked}`: `unlinked` counts the instances made plain |
| `master.edit` | `{document, owner, master, name, already_open, switched}`: `document` is the master window's id |
| `master.from_shapes` | `{stencil, id, name}`, and `notes` when a table was made an ordinary group. With `take` true also `taken`, what `shape.delete` answers for the shapes that left the page |
| `master.icon` | `{stencil, master, icon: {format, bytes}, changed}` |
| `master.icon_pixels` | `{stencil, master, from, pixels}`: 32 rows of 32 colors as `master.icon` takes them, or `null` where there is no icon that can be read, or nothing to draw |
| `master.move` | `{stencil, moved, changed}` |
| `master.new` | `{stencil, id, name}` |
| `master.parts` | `{document, master, shapes, rows, truncated}`: the shapes of the active master window as a tree, each with its id, name and type (shape, group, guide or foreign), a group's members under it. At most 5,000 rows are listed. It is refused when the active document is no master window |
| `master.paste` | `{stencil, added: [{id, name}]}`, and `notes` about the copies when the shapes pasted are copies of masters, or when a table was made an ordinary group |
| `master.properties` | `{stencil, master, name, changed}` |
| `master.rename` | `{stencil, id, name, was, taken}`: `name` is the name given, and `taken` is true when another master held the name asked for |
| `master.update_icon` | `{stencil, master, icon: {format, bytes}, changed}` |
| `master.uses` | `{shapes, others}`: the instances a delete would make plain, and the words a delete would refuse with, or null |
| `document_stencil.set` | `{on, held}` |
| `document_stencil.settings` | `{on, held}` |
| `pattern.delete` | `{id, name, shapes}`: `shapes` is how many shapes had the pattern |
| `pattern.duplicate` | `{id, name}` of the copy |
| `pattern.list` | `{stencil, patterns, total}`: each pattern as `stencil.list` gives a master, with `kind`, `mode`, `scaled`, `name_u`, `unique_id`, `empty` and `built_in`. At most 1,000 are listed, and `total` counts all |
| `pattern.new` | `{id, name, kind, mode, scaled}` |
| `pattern.properties` | `{id, name, kind, mode, scaled, taken, changed}` |
| `pattern.uses` | `{id, name, kind, mode, scaled, used, shapes}` |
| `stencil.add_quick` | The group as `stencil.quick` gives it, and `changed` |
| `stencil.close` | `{id, closed}` |
| `stencil.copy` | `{page, copied}` |
| `stencil.edit` | The stencil's entry as `stencil.list` gives it, with `document_id`, `editable` true and `unsaved`; with `on` false, `editable` false and `discarded` |
| `stencil.icon` | `{format, bytes, data}`: the icon as base64 text and its kind (`ico`, `png`, `bmp`, `gif`, `jpeg`, `emf`, `wmf` or `unknown`) |
| `stencil.my_shapes` | `{kept_in, files: [{name, title, type, bytes, open, editable}], count, more}`: by name, then Favorites. At most 256 files are listed, Favorites kept, and `more` counts the rest |
| `stencil.new` | The stencil's entry, as `stencil.edit` gives it |
| `stencil.open` | `{id, name, already_open, masters, masters_total, file: {variant, bytes, warnings, warning_count, skipped_count}}`, `masters` as `stencil.list` has them. For an `id`, `{id, name, builtin, already_open, masters_total}`, with `bundled: true` for a bundled stencil |
| `stencil.quick` | `{stencils: [{stencil, name, builtin, customized, masters}], offer: {stencil, masters}, readable}` |
| `stencil.remove_quick` | The group and `changed`, false when the master was not in it |
| `stencil.reset` | The group and `changed` |
| `stencil.save` | The answer of a save (`{bytes, variant, dirty, parts, warnings, warning_count, ...}`), with `stencil` |
| `stencil.save_as` | For a stencil open for editing, the answer of a save with `stencil`. For a copy, `{copy_of, closed, path, masters, left_out, stencil}`: `closed` is the original's id, `stencil` the copy, open for editing |
| `stencil.search` | `{text, mode, words, matches, listed, truncated, stencils_left_out, searched, total, complete, results: [{id, name, builtin, open, masters}], near?, not_loaded?, notes?}` |

The master commands and the commands that make, edit and save a stencil run from the command line, the control channel and MCP.
The Shapes window makes, edits and saves stencils, and [changes their masters](#changing-the-masters-of-a-stencil) from a master's menu and
by key. Show Document Stencil lists the drawing's own masters there. My Shapes and Add to My Shapes are [in the window](#my-shapes-in-the-window).

## Undo of a change of a stencil

Each step made in a stencil open for editing is a step of the drawing's one undo history, under its own name,
in the order it was made among the drawing's. `edit.undo` and `edit.redo` of the drawing take it back and put it again in the
stencil, whose listing follows at once.

* A step that changed only a stencil leaves the drawing the very document it was, so the drawing is no more unsaved than before,
  and its answer names no selection.
* `master.from_shapes` with `take` true is one step for the page and the stencil: one Undo gives both back. The shapes of a master
  window are taken in a step of the window, and the master is a step of the drawing.
* The next edit, of the drawing or of a stencil, ends the redo steps of the drawing and of every stencil.
* A stencil keeps at most 200 steps and 32 MiB of them. When its oldest step goes, it goes from the drawing's history too, and
  when the drawing lets go of its oldest step, the stencil does. A step that also changed the page stays, for the page.
* `stencil.close`, and `stencil.edit` with `on` false, take the stencil's steps out of the drawing's history. The drawing's own
  stay.
* When another drawing takes the place of this one, a stencil open for editing keeps its changes and its unsaved mark, and has
  nothing to undo.
* `document.run` of `edit.undo` or `edit.redo` in a stencil is refused: "A change of a stencil is a step of the drawing: undo it
  there." A master window has undo steps of its own.
* Masters added to a file of My Shapes that is not open for editing are written at once, and are no undo step.

The step of an Update, Master Changes, keeps the master's window that the Update closed. Undo of the step gives
the window back with its page as it was when the Update was made, and with its own undo steps.

* The window's Undo (the button, its list and the key) opens it and shows it in front. For a program `edit.undo` opens it with
  `window: true`. Without it nothing opens, and the answer's `master_window` is `{owner, master, reopened: false}`.
* It opens only when Master Changes is the last step taken back, and when the master is there.
* A window of the master that is open and unchanged takes the page and the steps. One with changes of its own keeps them, stands
  in front, and `says` tells so. With eight master windows open none is opened, and `says` tells why.
* `edit.redo` of the step closes the window again when nothing was changed in it after it opened. A changed one stays open.
* Through `document.run` the window opens behind the document that is active.
* What the window holds counts with the memory of the drawing's undo history, and goes with the step. It is in no file.
* Only the update is a step of the drawing. To open a master's window, to close it unchanged and to close it with No are no steps.
  The reference application makes a step of each. DiaCraft differs by choice: Undo in the drawing takes back what was changed.

## The Document Stencil

**What it lists.** The drawing's masters are listed in the order the drawing keeps them. A hidden master is left
out. So is a master that is a line pattern, a line end or a fill pattern by its `PatternFlags`, whether a shape uses it or not.
The pattern choices of Line and Fill are not changed by that.

**Whether it shows.** `document_stencil.set {on}` keeps the state with the drawing, and `document_stencil.settings`
answers it. `.vsdx`, `.odg` and `.diacraft` keep it. It is off for a drawing that says nothing. It marks the drawing unsaved,
is no undo step, and no undo turns it. In the window `window.documentStencil` sets it.

## Rename a master

**A taken name.** A name that another master of the stencil holds, in any case, gets the first free number after
a point, such as `star.1`.

**What a rename writes.** `Name` and `IsCustomName` 1. `NameU` stays. A master with no `NameU` gets its old `Name`
as one. The master gets another `UniqueID`.

* An instance whose `Name` is the old name, or the old name with a point and digits, takes the name given and keeps the digits.
* It keeps its name where another shape of its page holds that name. Its `NameU` stays; one with none gets its old name.
* `master.properties {name}` writes a name the same way.

## Delete a master

**A master in use.** Every instance of a deleted master, and every member of one, becomes a plain shape, where it
was and as big, and the master goes. It is one undo step, named **Delete Master**, or **Delete** with `by_key` true.

* A style, a page, another master, a data graphic or the document's sheet that names the master keeps it. So does a shape that
  names it by `USE` and is no instance of it, but for a pattern: the shapes that name one keep their cells.
* A master open in a master window keeps it. A call that would change more than 100,000 instances, 1,000,000 members or
  10,000,000 cells, sections and rows is refused.
* One master that is refused refuses the call. `master.cut` deletes the same way.

## A master in the window

`master.edit` makes the master's window the active document. In DiaCraft's window it gets a view of its own, with a tab beside the
drawing's ([The window of a master](window.md#the-window-of-a-master)). There a person goes back and forth between the two, sees them side
by side, and is asked at the end whether to update the master.

**The Document Stencil stays the drawing's while a master's window is in front.** `stencil.list` with `document` lists the drawing's
masters. `shape.drop`, `connector.add`, `data.create_shapes` and `stencil.copy` with `document` bring one of them into the window, as they
bring a master of a stencil file. A drop of the master that the window edits is refused, in words.

`master.close` makes the drawing the active document again, and brings the view of it that was in front last to the front.
An Update also moves and sizes the members of the instances of a master of several loose shapes:.
The command line and the MCP server have no views. There `document.activate` goes from one document to the other.

A master window belongs to its master, not to the master's `ID`. A master made after a delete can take the `ID` of the deleted one, and
an Undo can put that one back while the later master's window is open.

The window's master is then gone, and `master.close` with `update` true is refused. `master.edit` of the `ID` opens the master that has it,
in a window of its own. A Redo brings the window's master back.

## Built-in stencils that are open

`stencil.list` lists the built-in stencils that are **open**, in the order the Shapes window lists them,
then the stencil files. Its `available` holds the built-in stencils that are not open.

* A session starts with seven stencils open, Basic Shapes first. Any other stays closed until a template or `stencil.open` opens
  it.
* `file.open` of a stencil file opens them again. `file.new` without a template opens Basic Shapes and no other.
* A template sets the list to the stencils it names, and a drawing to the ones it names or its masters came from.
* `stencil.open {id}` opens a built-in stencil at the end of the list, and one open already answers `already_open`. So a drawing
  from Basic Diagram can open the flowchart stencil from More Shapes.
* **A stencil that is not open still drops by name**: `shape.drop` searches every built-in stencil.
* **`stencil.close` closes a built-in stencil too**, as a title's **Close** does in the window. More Shapes or `stencil.open {id}`
  opens it again, and a template decides which are open at the start.
* The list belongs to the session, a plain list of ids as long as the catalogue. It goes back with the session when a command
  fails, so a failed batch puts it back.
* **The Shapes window keys the list it read on the open built-in stencils as well as the stencil files.** It forgets the list
  when another drawing or a file begins, so a drawing from a template lists the stencils the template opened.
* **An answer that carries `stencils` also clears the stencil shown**, so the first stencil that the template or the drawing names
  is shown. A file that names none leaves the stencil shown as it was. A template opened as a file
  counts as another unnamed drawing (Drawing3), as `file.new` does.

## Stencil files

`stencil.open` reads a stencil file. The session keeps it with the other **open stencils**, which are no part of the drawing,
its history or its file, and stay when the drawing is replaced. `shape.drop {stencil: "file-1", master: ...}` puts one of its
masters on a page.

**The path.** The file is read by the one reading path of `file.open`.

* A folder, a device and a pipe are refused before a byte is read. A pipe swapped in later is opened without waiting and
  refused.
* A file over the cap `file.open` takes is refused from its size and from the bytes that came, and the reader's own limits
  apply.
* A link is read through to the file it leads to. With automation roots in force (`--automation-read-root`), the real path must
  lie in a read root, and that real path is what is opened. With none, a program names any path the user can read.
* A refusal says in words what is wrong, and holds neither the path nor text of the file: no such file, not a file, not a
  drawing file, damaged, too big, and **not a stencil**. A drawing or a template is no stencil, judged by the package's content
  type and not its name; an extension that disagrees is a warning.
* **Macros never run.** The reader does not take a `.vssm`'s project.

**Open stencils** are numbered `file-1`, `file-2` and so on for the session, and an id is not given again after its stencil is
closed. A VSDX stencil's name is the title its core properties state, else the file's name without its type.

* At most **16** are open. Their opens together read at most what the reader allows one file: 512 MiB of XML and 48 million
  items.
* Each stencil is charged what its open read, not the size of its file: a file of a few megabytes may inflate to hundreds.
  A refusal says so and names `stencil.close`.
* **A stencil is held as its file**: a `.vssx` or `.vssm` as a `.diacraft-stencil`. The open reads every part once, so a damaged
  file is refused there, and keeps the bytes and the list of the masters. The file may be moved or deleted while the stencil is
  open.
* A master is read from those bytes when a drop, Change Shape, a tile or its icon asks for it. The 32 masters used last are
  kept, up to 16 MiB with their pictures. A larger master is read each time, and only where there is memory for it.
* The memory a stencil counts for is its file, its document part, its list and the masters kept. A stencil open for editing is
  read whole.
* **The same file opened again** (by the file a link leads to) is the stencil that is open, `already_open`, and is not read
  again.
* A command or batch that fails puts the open stencils back as it found them, so a batch that opened one and then failed leaves
  it closed.

**A listing.** `stencil.list` gives the built-in stencils, each with `builtin: true`, then each opened stencil as
`{id, name, builtin: false, masters, masters_total}`. A master is `{id, name, width, height, connection_points, one_d, hidden,
icon}`.

* `id` is the master's `ID` as text, as a built-in master's is, so a window sends it back as `master`.
* `width` and `height` are the master shape's `Width` and `Height` in inches. For a master of several shapes they are the box
  of the first 8. At most 10,000 shapes of a stencil are sized; a master past that share is listed at 0 by 0, and its drop reads
  the size from the master.
* `connection_points`, `one_d` and the count of top-level shapes leave out the master's deleted shapes (`Del`). `one_d` says
  whether the shape has `BeginX`, `BeginY`, `EndX` and `EndY`.
* `hidden` is the `Hidden` flag: a window may leave such a master out, and it is listed all the same.
* `icon` is `null` or `{format, bytes}`. An icon that is not base64 or is too large gives `icon: null` and `icon_refused`
  with the reason.
* **At most 2,048 masters of a stencil are listed.** `masters_total` says how many there are, and a master past the list
  drops by its `ID` or name all the same. A master whose `ID` an earlier one holds cannot be told from it and is left out, and
  `masters_ignored` counts those.
* `stencil.icon` answers an icon's bytes; a window draws the master itself where there is none. An icon is read by its letters
  only: over 400,000 characters of text or 256 KiB decoded it is refused, and a stencil's icons together are read to 32 MiB of
  text. The file's `IconSize` is never read.
* `stencil.save`, `stencil.save_as` and a save of a drawing as a VSDX type give each master that DiaCraft made or changed an
  icon, so that another program shows its picture ([Save](file.md#what-a-vsdx-save-writes)).

**Which master `master` means.** A whole number, or text that is one, is a master's `ID`. Any other text is a
name, in any case, with spaces, hyphens and underscores alike. It is matched against `Name` first, then against `NameU`, so the
old name of a renamed master finds it until another master has that `Name`. Of two masters of one name the first is taken.
An `ID` wins over a name.

**A master the drawing holds.** `BaseID` names a master across drawings and `UniqueID` names it in one. A copy keeps
both, and a change of a master gives it another `UniqueID`. A drop takes the drawing's master that the first of
these rules finds:

1. **By name.** The drawing's master has `match_by_name` on ([`master.properties`](#stencil-commands)), and its `NameU` is the
   stencil master's in any letter case. The `Name` stands for a missing `NameU`. The same setting in the stencil's master says
   nothing.
2. **By `UniqueID`.** The first three groups are the same in any letter case, and so are the `BaseID`s where both have one.
3. **A built-in stencil's master by `BaseID`,** while nobody changed the drawing's copy. It counts as unchanged when the third
   group of its `UniqueID` begins with 4, or when it has none. Of several, it is the one with the same `NameU`, else the first.
4. **By `BaseID`,** where one of the two masters has no `UniqueID`. Of several, it is again the one with the same `NameU`.
5. **By what it holds,** where neither id of the stencil's master can be used.

With none found, the stencil's master is copied into the drawing under a free name, and no question is asked. The
drawing's own master and its shapes stay as they are.

**Rule 1 comes before the masters that make more than one shape.** A Pool, a Lane, a Swimlane, a Separator or a report of a
built-in stencil builds its shapes in a way of its own. Where the drawing has a master of its own under that name, with
`match_by_name` on, a drop places an instance of the drawing's master instead.

* **After a change on either side** a drop has the stencil's look. A second master of the same `BaseID` comes in beside the first,
  whether the stencil's master was changed or the drawing's. To give the drawing's look to later drops too, set `match_by_name` on
  the drawing's master.
* **Where the rules hold.** A drop from a stencil file, My Shapes or a built-in stencil, Quick Shapes, AutoConnect, a connector
  drawn from a stencil's master, Change Shape, and a paste of another drawing's shapes. In a paste, rule 3 needs both masters
  unchanged. A stencil file goes by rule 2 also when it is a copy of a built-in stencil.
* A drop from the Document Stencil takes the very master that was dropped.
* **Only the dropped master is judged.** The masters that its formulas name, as a list's items and a pattern, are the drawing's
  where it has them, changed or not.
* What DiaCraft brings in by itself goes by the `BaseID`, changed or not: the masters of line ends, line patterns, fill patterns,
  data graphics and color sets.
* A copy keeps its `BaseID` and its `UniqueID`. When the first three groups of its `UniqueID` are another master's in the
  drawing, it takes one worked out from its own, and `notes` says so. Rule 2 finds the copy by that one at the next drop.
* An id that two masters of the stencil hold says nothing about either, and counts as missing.
* A master whose two ids are both shared, or that has none, is matched by what it holds. The drawing's master must share an id
  with it, or have none and the same name. It must also be exactly what would be added. Else a copy is added.
* What it holds includes its pictures, by their bytes: the same cells with another picture are another master. The part and the
  relationship that name a picture say nothing. An object that shows a picture of itself is not that picture.
* What a save gives a master says nothing, so a drawing that was saved and opened again still has the stencil's master. Where no
  master of the drawing holds it as it came, **the two are compared as a save would write each of them in a drawing with no shape
  made from it**. So these tell nothing:
  - an icon where one of the two has none, and a `CompressionType` where a
    bitmap names none. One that the picture's bytes do not have is the master's own;
  - the higher numbers of shapes that were numbered under 4;
  - a cell with the value that a save would give it: the rest of a text block that states some of its seven cells, `NoFill` of an
    open path, the cells of a layer's row, the box of a picture;
  - a row of letters, paragraphs or tabs that none of the master's own words name;
  - the numbers of the rows of a path and of the runs of a text, whose order counts;
  - a face that is left unsaid, where the other names the default face, also when the drawing's table of faces lacks it;
  - the place of a cell before or after the sections of its sheet.
* A formula counts, and the result it was saved with does not: the drawing works out `USE("Inner")` again when the master Inner
  comes.
* What a shape is and does goes by its master's `BaseID`, so a shape of a changed wall is still a wall.
* A copy of a built-in master that was changed in DiaCraft 0.3.0 or before counts as unchanged, for it has the `UniqueID` it came
  with. A drop takes it with the look it has.

**The ids of a changed master.** A command that changes a master gives it another `UniqueID` in the same undo
step, and its `BaseID` stays. So a changed master is told from the one it was copied from, in every file format.

* It holds for a master of the drawing and for one of a stencil open for editing. The commands are Edit Master's update, Rename
  Master, Master Properties, and a change of a cell, a row, a section, Shape Data or alt text of the master or its shapes.
* A command that leaves the master as it was gives none. Neither does a save, a theme, or a move in the stencil's list, nor what a
  master is given as it comes in: its `ID`, its name and its `UniqueID`.
* Undo gives the first `UniqueID` back, and Redo the second one again.
* The one it gets is a version 8 GUID, so its third group begins with 8. It is a hash of the `BaseID`, the old `UniqueID` and what the
  master holds after the change. No other master there has its first three groups.
* A `USE()` of the old `UniqueID`, in a page, a style or a master, names the other one after the step. So does the theme of a color
  set whose master was changed.

**The name of a master that a command brings in.** A master added to a drawing, or to a stencil, keeps its name
where no master of the target holds it, in any letter case, as `Name` or `NameU`. Else it takes its name with a point and a
number, the same number on both (of the master commands).

* **A master copied from a stencil file, another stencil or another drawing takes the `ID` it gets as the number**, such as
  `Thing.6`. Where another master holds that name too, it takes the next number that is free.
* **A master that DiaCraft makes itself takes the first number that is free**, from 1 on, and so do the line ends and patterns
  it brings. A copy put in My Shapes does too. So the US and metric masters of one built-in shape are `Rectangle` and
  `Rectangle.1`.
* It holds for `shape.drop`, Change Shape, AutoConnect, a built-in master and the line ends and patterns it brings, a paste of
  another drawing's masters, a master put back by a paste, `master.copy_to`, My Shapes and the formats that are imported.
* A `USE()` of the master, in a master or shape that came with it, is written with the name it got.
* A drawing that is opened keeps two masters of one name as its file has them, and so does a copy of a whole stencil.
* A master the drawing holds already is found, whatever number it took, so a second drop adds none. A master with no
  `UniqueID` and no `BaseID` is found under its number too.
* A changed master is another master. After Thing was changed in the stencil or in the drawing, the next drop brings a second
  one, such as `Thing.2`, and one more change a third. Set `match_by_name` on the drawing's Thing, and no more masters of that
  name come.
* A data graphic's style master takes the number after a space.
* Instances of a built-in master (in [clipboard.md](clipboard.md)), Inventory and BPMN's summary call it by its name
  without the number, so the US and metric masters of one shape count as one kind.

**A master of an earlier release.** A built-in master that is redrawn writes another `BaseID`.

* A drawing that holds the master 0.2.8 or 0.3.0 wrote keeps it, through every save. A drop and Change Shape bring the redrawn
  master beside it.
* A shape of the old master is known for what it is and does. A wall stays open behind a door, a dimension follows its page's
  units, a milestone follows its timeline, and a line's label keeps its place.
* Its menu items and its handles work as those of the redrawn master do. An item that only the redrawn figure follows stays
  greyed: the sides of BPMN's Text Annotation and its Resize with Text.
* `crates/engine/src/stencil/former_identities.tsv` lists these identities. A `BaseID` that only a release before 0.2.8 wrote is
  no built-in master's.

**What a copy brings.** The master is copied under the next `ID` after the drawing's highest, or 1. A shape
that nothing below changes is shared with the stencil's model, not copied.

| What | Done |
|---|---|
| **Styles** of every shape and of the master's page sheet, and the styles they link to | Each style is looked for in the drawing by name and by definition, and used where found. One not found is added under a free `ID`, with its name; a style with the same `ID` and another definition is not the drawing's. The root style is the drawing's root |
| Style links | Only the copy's links are rewritten, and their old text goes with them, so a copy keeps no `ID` of the stencil's. A link to a style the stencil lacks is dropped, and a cycle of styles is cut where it closes. Names are not made unique, so a drawing can end with two styles of one name |
| **Colour table** entries named by a colour cell that holds a whole number above 23 | Found in the drawing by colour, else added under the same number when free, else under the lowest free number up to 253, and the cells rewritten. A number the stencil's table lacks is left as it is. A cell with a formula, such as `THEMEVAL` or `RGB`, is not touched |
| **Face names** of a `Character` row | Named by `NameU`, so no cell changes. A face the drawing lacks is added to its table with its attributes |
| **Theme parts** | Not copied. A master has no theme of its own, its custom colours ride in `User` rows, and its themed cells read the drawing's theme, or the root style where the drawing has none |
| **Pictures** the shapes show, SVG and WebP among them | Copied with the master. One the drawing holds already, by its bytes, is used; another is added once, however many shapes and masters show it, under a part name no picture of the drawing has (in [Pictures](clipboard.md)). The saved drawing gives it a relationship of its own. A VSDX stencil's picture may be an SVG or WebP part of another program |
| **Objects of other programs**, controls and anything else that names a relationship of the stencil's file | **The master is refused**, in words that name what it holds and count it. A master with a picture and an object is refused for the object |
| **A picture outside the stencil's file**, at a web address or in another file | **The master is refused.** Nothing is fetched |
| **A picture the file lacks**, or one past what a picture or a drawing may hold | **The master is refused**, and the words say which |
| **Other masters named by `USE()`** | Copied before the master, one by way of another, each as a master of its own, by name or `UniqueID` in any letter case. `brought_with` lists them. A name the drawing has is the drawing's master, and a note says so when it is not the stencil's. A named master that cannot come (it holds an object) is left out, and a note names it. A name that neither has is noted. More than 1,024 refuses the copy |
| **Data connections and recordsets** | Not copied. The shape's own data rows come along as cells and text |
| **The icon** | The text, as the file had it |
| **Macros** | Never read, never copied |

A relationship is found by its namespace, not by its prefix.

* A prefix that the kept text binds to the relationships namespace, in either form of the standard (`http://schemas.openxmlformats.org/officeDocument/2006/relationships`
  or the Strict `http://purl.oclc.org/ooxml/officeDocument/relationships`), makes every attribute under it a relationship.
* Within one sheet, the declarations on the elements above a kept node are in scope: the shape, style or master the sheet
  belongs to, the sheet, the section, the row and the cell. A sibling's binding is not seen, and the shapes above and the
  part's root are not followed.
* An outer binding only adds: one to another namespace is not believed, and its prefix is judged as unbound.
* A prefix bound out of sight is judged closed. `r` makes every attribute under it a relationship. Any other such prefix makes a
  relationship of each attribute named `id`, `embed`, `link`, `dm`, `lo`, `qs`, `cs`, `blip`, `pict`, `href`, `topLeft`,
  `topRight`, `bottomLeft` or `bottomRight`.
* The `Connect` rows, the `Raw` elements of a text and the styles the master reaches are looked at too.
* The bindings in scope are capped at 64 on one element and 256 at once; past either, the master is refused in words. Every
  node is charged to the meter before it is walked, so a wide element is refused before its children are stacked. The drawing
  is left as it was.

**The instance.** Everything about the instance is read from the drawing's master it names, which may
find to differ from the stencil's. That is its pose, whether it is a line, its `Type` and its members. The master is brought in
first, and a refusal after that leaves the drawing as it was.

* The instance holds only what differs: `PinX` and `PinY`, or for a one-dimensional master `BeginX`, `BeginY`, `EndX` and `EndY`.
  Where a master shape lists layers, the shape that stands for it also holds a `LayerMember` of its own (in
  [page.md](page.md)).
* A line is dropped with its ends where the master's are, moved so that their middle is the place. A pin the master holds as a
  number is set at `begin + (LocPinX / Width) * (end - begin)`, which is the middle only when `LocPinX` is half the width.
* A line whose master's `PinX` or `PinY` formula reads neither end of its axis, such as `Width*0.5`, gets `PinX`, `PinY`,
  `Width` and `Angle` on the instance as formulas of the ends, so that it stands between them. A built-in line master with a
  plain frame holds those formulas itself.
* Its `Type` is the master shape's. Its name is the master's alone for the first instance on the page (`Process`), and with
  the `ID` for a later one (`Process.5`).
* **The place is the centre of the shape's box**: the pin goes where the centre lands once `LocPinX`, `LocPinY`, `Angle`,
  `FlipX` and `FlipY` are applied. What reads a cell the instance holds is worked out again.
* A drop is **one undo step**, which takes the master and everything copied with it away too. The session's id mark goes above
  the instance's `ID` and its last member's.
* **A master of no shape is refused.** A master of one shape that is a group drops with that shape's members, and a master of
  several top-level shapes drops as a group.

**The members of a group master.** The instance lists every descendant of the master's shape, each standing
for its own by `MasterShape`, in the master's order: a reader other than DiaCraft draws nothing for a member that is not
listed.

* Each member has an `ID` of its own on the page, above the instance's, depth first, with its master's `Type` and
  `MasterShape`.
* It holds no cell of its own but a local copy of its master shape's `Geometry`, and no size or pin.
* **A master of more than 5,000 descendants drops without its members below the top level listed.** The format lets an
  instance leave them out, and the resolver and the renderer take them from the master.

**A master of several top-level shapes.** Its instance is a `Group` with a member for each top-level shape of
the master, each standing for it by `MasterShape`.

* **The frame is the joint box of the members on the master's page**, each member's box carried through its own pin, turn and
  flips. The group's `Width` and `Height` are the box's, its local pin the box's middle, and its pin the place. The group is
  neither turned nor flipped.
* A member's pin is in the group's frame: its master shape's pin less the box's lower-left corner, held as an override, or the
  four end cells of a line.
* A member that is not a line holds `PinX`, `PinY`, `Width` and `Height` as formulas of the group. Every other
  cell is its master shape's.
* The members' own descendants are listed under them when the whole tree is within 5,000 shapes. **A master of more than 5,000
  top-level shapes is refused** in words.
* A line member's pin held as a number is set where its ends in the group's frame and its `LocPinX` put it, once what reads the
  ends is worked out. A pin that is a formula is left to that recalculation.
* `connection_points` counts the `Connection` rows of every top-level shape, so a connector glues to a member, and its end
  follows when the group moves.
* The group moves, turns, flips, resizes, saves and reads back as any group. A deleted master shape (`Del`) is
  no shape of the master.

**An Update of a master of several loose shapes**. The members hold places and sizes of their own, so the Update writes them
where the master moved or sized a shape.

* A member whose place the master moved takes the place that a drop of the changed master gives, also where a person had moved it. One that
  the master did not move keeps the place a person gave it, on the page and beside the others. Each cell counts by itself.
* A length that the master changed is taken from the changed master, and one it did not change stays as the member has it. A turn, a formula
  and a guard that a person gave a member stay. Numbers within 0.001 inch are the same, so that a file which rounds them changes nothing.
* The box of the group grows by what the joint box of the master's shapes grew. The pin of the group (`PinX`, `PinY`) is never written, so it
  stays on the page. With the pin in the middle, a group that grows on one side moves its unmoved shapes to the other by half of the gain.
* All places in a group fitted anew round a moved member are off by one shift against the drop, and what
  the Update writes takes it too. The shift is the one that most members share, and of two as frequent the one of the longest member.
  After the Update such a group is fitted to its members again, as after any edit of them. Its pin and its box change by that, and nothing
  moves on the page.
* An instance made larger keeps its factor: the places and the sizes are taken times it. The factor of an axis is the length of its largest
  member over the length the drop gave it, so a group fitted anew round a moved member is not taken as larger.
* A group whose `Width`, `Height`, `PinX` or `PinY` holds a formula or `GUARD`, or whose `LockCalcWH` is set, keeps its box. Its members
  take the shares of the changed master's drop inside it.
* A shape that the master gained stands where a drop of the changed master has it. One that a person put into the group by hand stays.
* A write to a stored master (`sheet.set_cell` with `master`) moves no member.

**An Update from one shape to several, or from several to one**. The instance keeps its `ID` and its pin on the page, so
connectors, containers, data links and comments still find it.

* **One shape to several.** The instance becomes a group round its pin. It is neither turned nor flipped. The first shape keeps the turn and
  flips a person gave the instance, and takes its words, formats, Shape Data, links, connection points and layer. A connector glued to a
  point of the shape is glued to that point of the member, and one glued to the whole shape stays on the group.
* A size made by hand is a factor for the whole: the added shapes are placed and sized times it.
* **Several shapes to one.** The group becomes that shape at its pin, with the size the member had in the group. Words and formats of the
  member that stayed go to the shape, and those of the others go with them. A shape put into the group by hand stays on the page.
* A local pin that a person gave the instance (Pin Pos) stays with it.
* Where no shape of the master stays, the instance is a fresh drop at its pin.
* A line whose master gains a second shape stays as it is: a group would lose its glue.

### Stencil files in the window


* **More Shapes, Open Stencil** shows the native file chooser (`.vssx` and `.vssm`, and every file as a second filter) on a
  thread of its own, and opens the file it gives. It does nothing where the app has no chooser (the web), and
  while one is open.
* The stencil gets **a title row of its own**, named for its title or its file, and becomes the stencil the Shapes window shows.
  The same file chosen again is the same stencil.
* A refusal (not a stencil, damaged, past a limit, no such file) is told in the status bar, and nothing changes.
* **Close on the title's menu** sends `stencil.close`. The Shapes window then shows the first stencil if it showed this one, and
  a drawing that took masters from it keeps them.
* **A tile for each master that is not hidden**, at most 2,048 of a stencil, in the file's order.
* **A tile is drawn from the master's icon** when it is an ICO, a PNG or a BMP (sides to 256 pixels, every offset checked).
  Else, where the master's shapes show a picture, it is the master as a page draws it, 144 pixels on its longer side. Else it is
  drawn from the master's own outline. Both are drawn in a session of its own, which takes the model the window holds, so the
  file is not read again and the person's drawing is never used. Else it is a box of the master's size.
* A built-in one-dimensional master's tile has its line ends and pattern, and a group master's tile its members, a block arrow
  with two ends among them. A master whose drop places several shapes, such as a list with its items or a chart's frame with its
  rows, shows them all. A Swimlane and a Pool show their own shape, without the flowchart a drop makes round it.
* A built-in connector's tile keeps a level or upright path as the master holds it, with no step. A slanted one it shows with the
  right angles that a drop draws. The ghost under the pointer shows what the drop will make.
* **The tile of a baseline or a multi-ordinate shows three lines**, or three leaders, as the shape has once two of its handles are
  pulled past its end. After a drop it has one, and its tile would be that of the single dimension. What is dragged is what a drop
  gives.
* Figures and icons are read for the tiles in view only.
* **A tile's outline follows every curve of its master as the page draws it**, within a two-thousandth of the master's longer side.
  A master with more curves than 40,000 points hold has straight pieces for the rest.
* **A tile shows all that its master draws**: a part that stands outside the shape's frame is inside the tile's square too, with
  the margin of the other tiles. A shape that would be a speck in its frame, about a third as long or less, fills the tile: a check
  box, whose words the tile leaves out. The preview under the pointer while a tile is dragged, and AutoConnect's preview on the
  page, show the shape at its own size.
* A line that reaches more than three times as far as the shape (the leader of an evidence marker, the line of a lifeline) is cut
  at the picture's edge, so that the shape keeps its size. All else is shown, and the beginning of that line. Where such lines are
  all that is drawn (the pattern of a flexible duct, whose own box is a speck), nothing is cut.
* **A tile is drawn in one ink, as thin outlines, and shows what tells its shape apart:**
  * A closed part that the page fills with black, or with the colour of the shape's own line, is solid. A part with something
    lighter or words on it, a part with a hole and a drawing in other colours keep their outlines.
  * A broken line is broken, with four dashes at least on each straight stretch and round a curve. The dashes are made smaller for
    that, and a stretch that is too short for them is whole. A shape in rows of dots alone is whole, with the thinner pen. A line
    whose pattern is a master shows the marks the page puts along it.
  * Every line has its ends. An end that is a master is that master's art, as large as a tile gives a mark.
  * One to three letters inside a closed part are shown, and so is a shape that is nothing but words. Neither is shown under
    6 points. A name beside a symbol is left out. The letters are the ones a drop of the shape writes, in the window's own face.
  * Lines that would run into one another are drawn with a thinner pen, and one thick black ring with a heavier one.
  * Two dozen or more small boxes side by side, each under 2 points, are drawn as the box round them: the months of a year.
  * Where the page fills some parts of a shape with one colour and the parts beside them are white, the coloured ones have a
    pale tint: the two sets of a Venn diagram.
  * A filled path made of parts that bridges join is outlined as those parts, and a line walked out and back is drawn once.
* The drag image and the preview of an AutoConnect arrow fill the same parts.
* A tile's figure or icon is clipped to its card and to the gallery, so a sharply turning outline cannot draw over the pane or
  another card.
* A tile is dragged onto the page, or selected and inserted with Ctrl+Enter, and sends `shape.drop` with `stencil`. A master
  the engine refuses is told in the status bar in the engine's words, and the drawing is as it was.
* The window commands are `shapes.openStencil {path?}`, the chooser when `path` is left out, and `shapes.closeStencil {id}`.

A file a person chooses is read beside the window's thread, so the window goes on while it is read and the
drawing goes on being edited.

* The title list has a row with the file's name and **Reading...**, greyed, under the stencils. **Close** on the row's menu stops
  waiting for the file. When the stencil is open the row goes, and the stencil is the one on view. A refusal is told in the status
  bar.
* **One file is read at a time.** Further choices wait in the order chosen, 16 at most.
* A session made for the read runs `stencil.open`, and the window takes the model it read, without reading the file again
  (`Session::reopen_stencil_file`). A file that changed between the two steps is read again, on the window's thread. While a
  drawing is being opened, a stencil that has been read waits for it and goes into that drawing. No further file is read meanwhile.
* **The files that wait when the opening of a drawing begins go into that drawing too**, also where it opens in a tab of its own
  ([window.md](window.md#opening-a-drawing)). A file chosen after that is for the drawing on view. It waits there, and is read when
  that drawing is in front again. Where the opened drawing takes the place of the one on view, it goes into the opened one.
* A program's `stencil.open` and `shapes.openStencil {path}` answer when the stencil is open: they read the file where they are
  asked for. So does the browser, which has no thread, with a file the person chose.
* **A drawing read from a file is a session of its own.** The thread that reads it opens the window's stencils again in it, by
  the paths they came from.
* A stencil may be gone, changed into something else, or too large for the memory a read may use beside the drawing. It is
  then left out of the list, and named in the status bar and in `stencil_notes` of the open's answer. The ids are numbered again
  from `file-1`.
* A stencil a program opened through the control channel is kept by its path too.

### Stencils made, edited and saved in the window


* `New Stencil (Metric)` and `New Stencil (US Units)`, in More Shapes and in the Developer tab's Stencil group, send
  `stencil.new {units}`. The Shapes window shows the stencil it makes, whoever sent the command. Both are grayed with no drawing open.
* **The mark.** The title row of a stencil with changes that are not saved has a small pencil in the accent color at its right,
  and its accessible name ends in ", not saved". A save takes the mark away. A stencil open to read only never has one.
* **Edit Stencil** on the title's menu is ticked while the stencil is open for editing, and sends `stencil.edit {stencil, on}`. It
  is grayed on a stencil that comes with DiaCraft, with the engine's words as its tip. It is grayed also while a stencil with no
  file is edited, which has nothing to go back to.
* **Save** is live on a stencil open for editing. It sends `stencil.save`, and asks for a file where the stencil has none.
* **Save As...** is live on every stencil. The dialog starts in My Shapes and offers `.diacraft-stencil` first. Of a stencil that
  is not open for editing the engine writes a copy. The copy stands where the original stood in the list, and is the one on view.
* **Properties...** is grayed.
* **The question.** **Close** on a stencil open for editing, and **Edit Stencil** turned off, ask before they throw changes away:
  **Save**, **Don't Save** and **Cancel**. The words under the question are "The stencil is closing." or "Edit Stencil is being turned
  off." A changed master window of the stencil is asked about first. Save writes the stencil, to its file or to one the Save dialog
  gives, and goes on. A program is not asked: the engine refuses its `stencil.close` and `stencil.edit {on: false}` without
  `discard`.
* **A file changed on the disk.** Edit Stencil reads the file as it is, and the status bar says so. Save asks before it writes
  over such a file.

### Stencils that come with DiaCraft

A **bundled** stencil is one whose file the program reads from its stencil folder like any other stencil's: the five crop
stencils and `residential-electrical-clipart`.

* **A built-in stencil file that cannot be used** is the error `stencil_unavailable`, in words that name the stencil
  first. The folder or file is missing, the file is from another version of DiaCraft or damaged, memory is short, or the reader
  refused it. `shape.drop`, `shape.change`, `shape.format` with a pattern master and every other command that needs a master of it
  answer the same and change nothing.
* `stencil.close` closes a built-in stencil too. It leaves the window's list, More Shapes opens it again, and a drawing that took
  masters from it keeps them.
* `stencil.open` refuses a drawing, a template and a file that cannot be read, in words. A file that would be read alone but not
  beside the open drawings and stencils is `out_of_memory`. So is a stencil past its slice of 192 MiB while another file is
  being read. The masters are read one at a time, so their number does not bring it there; thousands of shapes on the
  stencil's own pages do.
* `stencil.open` does not wait for a read that is running, as `file.open` does for up to 30 seconds. A file that the memory a
  read may use (2.6 GB for the process) cannot hold alone is `too_big`.

**In the browser** the page fetches a stencil's file. A command that needs a master of a stencil whose file has not
come answers `not_loaded` before it changes anything; the stencil's id is in `stencil`.

* The error text reads `shape.drop failed (not_loaded): Arrow Shapes is not loaded yet.`
* The commands that wait are a drop, Change Shape, AutoConnect, the format painter with a pattern master, and an action that adds
  a master. So are `stencil.open` of a bundled stencil and a `command.batch` that holds one of them, which answers `not_loaded`
  whole.
* The window runs the command again when the file has come, saying "Loading Arrow Shapes…" in the status bar meanwhile. If the
  stencil fails, the status bar gives the failure ("Arrow Shapes could not be loaded: the server answered 404.") and nothing
  changes.
* `stencil.open {id}` of a built-in stencil, `stencil.list`, `stencil.search` and More Shapes read no file and never answer
  the error `not_loaded`.
* **The list of shapes.** The browser's program starts with the shapes of Basic Shapes, Basic Flowchart and
  the line ends, and with the name of every other stencil. The page fetches the list of the other stencils' shapes once the window
  has drawn, whether or not it is needed. Until it is here:
  * A command that names a shape no row here holds answers `not_loaded` with `stencil` `stencil-masters`. So does every open of
    a file, and a paste of another drawing's shapes or of a diagram.
  * The error text reads like that of a stencil's file: `shape.drop failed (not_loaded): The list of shapes is not loaded yet.`
    Nothing has changed, and the window runs the command again when the list has come.
  * `stencil.list` and `stencil.open` give such a stencil with `masters: []`, its true `masters_total` and `not_loaded: true`.
  * `stencil.search` searches what is here. It says `not_loaded: true` and `complete: false`, and a note says so in words.
  * If the list cannot be had, the two built-in stencils go on working. The next command that needs it asks for it once more.
* **A bundled stencil that waits for its file is listed by the window at once**, by the title the index holds, with
  Loading or the failure. That is one `stencil.open` was asked for, and one a drawing, a template or a sample lists, whose open
  warns `the stencil Flowers was not opened: Flowers is not loaded yet.`
* The engine opens each waiting stencil in its place in the list when its file is here, and the window takes that warning back.
  `stencil.list` lists only the open ones. A waiting stencil closes too: it is not opened when its file comes, and a save does
  not list it.
* A program that reads the files itself (the desktop, the command line, MCP) never waits.

## Basic Shapes and Basic Flowchart

**Basic Shapes** holds 58 geometric figures, which DiaCraft draws in code. Regular figures are plain trigonometry, and every
other figure is built from the words about its look and the connection points, handles and locks its specification records.
Nothing is traced from, or measured on, another application's drawing.

- Each figure's geometry and text block are formulas of `Width` and `Height`.
- A figure with a handle reads it through a `User` cell that holds it to its limits, so a handle written beyond the box still
  draws a figure.

**Basic Flowchart** holds twenty-three symbols, in the order of the Shapes window. The drawings are plain geometry, DiaCraft's
own: nothing is traced from another application's stencil.

- **The names** are the generic ones of the public notation. Thirteen come from the symbol tables of
  [Flowchart (Wikipedia)](https://en.wikipedia.org/wiki/Flowchart), which names ISO 5807.
- Delay, display, internal storage, summing junction and or are the other symbols that general descriptions of ISO 5807
  flowcharts list, and the article does not name them.
- Two take the reference application's names, as its stencil's specification gives them: **Start/End** (`terminator`) and
  **Subprocess** (`predefined_process`). Their other names, Terminator and Predefined Process, and their ids still find them.
- The article's annotation symbol is not a master: it has one place to join.
- **The fourteen masters that are not marked extra** take the facts of the stencil's specification. Those are the metric
  sizes of the two files, the connection points as shares of the box, and the text block.
- They hold 8 pt text with 2 pt margins, a 0.24 pt line, the stencil's quick style, `ObjType` 1, and the layer Flowchart. The
  two references are on the layers Connector and Flowchart.
- They hold the data and menu rows of [the catalogue of a master](#the-catalogue-of-a-master), and the `User` rows
  `DefaultWidth`, `DefaultHeight` and `ResizeTxtHeight`.
- The Quick Shapes of the stencil are Process, Decision, Subprocess, Start/End, Document and Data.
- The reference application's Dynamic connector, hidden in its stencil, is DiaCraft's connector: `connector.add` and the
  Connector tool.

| Id | Name | Size | Drawn as |
|---|---|---|---|
| `process` | Process | 1 × 0.75 in US, 25 × 15 mm metric | rectangle |
| `decision` | Decision | 1 × 0.75 in US, 25 × 15 mm metric | diamond; the text block is 0.833 of its width by 0.75 of its height |
| `terminator` | Start/End | 25 × 10 mm | stadium: half circles of radius half the height at the two ends |
| `data` | Data | 25 × 15 mm | parallelogram leaning right, the slant a quarter of the height; the side points on the box's sides |
| `document` | Document | 25 × 15 mm | rectangle with a wavy bottom through an eighth of the height |
| `multiple_documents` | Multiple Documents (extra) | 1.5 × 1.0 in | three stepped sheets: a document in front, and the two strips that show above and beside it |
| `predefined_process` | Subprocess | 25 × 15 mm | rectangle with a line 0.12 of the width in from each end, which one control handle moves |
| `manual_input` | Manual Input (extra) | 1.5 × 0.8 in | rectangle whose top slopes up to the right from four fifths of the height |
| `manual_operation` | Manual Operation (extra) | 1.5 × 0.8 in | trapezoid, wide at the top, slanting in by a quarter of the height |
| `preparation` | Preparation (extra) | 1.5 × 0.8 in | elongated hexagon, points at the two ends |
| `on_page_reference` | On-Page Reference | 9 × 9 mm | circle, aspect locked |
| `off_page_reference` | Off-Page Reference | 12 × 12 mm | pentagon pointing down; `User.ShapeAppearance` (1 outgoing, 2 incoming, 3 circle, 4 arrow) chooses its form, as the menu's four rows declare |
| `database` | Database | 25 × 15 mm | cylinder on its side, ends 0.075 of the width deep, the right one past the box, its rim clear of the text block; five points, the fourth on the outer right end and the fifth inside it |
| `internal_storage` | Internal Storage (extra) | 1.0 × 1.0 in | rectangle with a vertical and a horizontal line, 0.15 in from the left and the top |
| `delay` | Delay (extra) | 1.2 × 0.8 in | rectangle with a half circle for its right end |
| `display` | Display (extra) | 1.5 × 0.8 in | a point at the left, a half circle at the right |
| `summing_junction` | Summing Junction (extra) | 0.5 × 0.5 in | circle crossed by its two diagonals |
| `or` | Or (extra) | 0.5 × 0.5 in | circle crossed by its horizontal and vertical diameters |
| `external_data` | External Data | 25 × 15 mm | left end bowed out, right end bowed in to 0.925 of the width |
| `custom_1` | Custom 1 | 25 × 15 mm | rectangle whose top dips to 0.8 of the height at its middle |
| `custom_2` | Custom 2 | 25 × 15 mm | box whose sides bow in to 0.12 and 0.88 of the width |
| `custom_3` | Custom 3 | 25 × 15 mm | rectangle with its top-right corner cut at 45 degrees, a fifth of the height deep |
| `custom_4` | Custom 4 | 25 × 15 mm | rectangle with a band across its top, a fifth of the height deep |

- **Arcs** are `EllipticalArcTo` rows through three points: a circle, or a half-ellipse whose ratio `D` is a formula of the
  box. So no sign convention for a bow is relied on.
- **A slant or a round end is a share of the height**, so widening a symbol keeps its angles and its round ends
  (`Width-Height*0.25`). Narrowing a terminator, delay or display below its height turns its round ends past each other.
  The ends of a database and the bows of External Data are shares of the width, so they stay clear of the text block at every
  proportion.
- **Strokes inside a fill** are `Geometry` sections of their own with `NoFill` 1, so that they do not punch the fill (a
  project rule). Such strokes are the lines of a subprocess, the end of a database and the cross of a summing junction.
- **Connection points of the nine extras** are the middle of each side, moved onto the outline where a side is slanted or
  curved. The specification's masters take its own places, two of Data's off the drawn stroke.

## The road shapes of Directional Map Shapes 3D

The sixteen road shapes are tiles that fit each other on a slant. A road runs 20 mm to the right and 10 mm up, or 20 mm to the
right and 10 mm down, and ends in an upright cut at a side of its box. To carry on Straight road 1, put the next tile one width
to the right and half a width higher: (+20, +10) mm, or (+0.787, +0.394) in. At the same height the two roads stand apart.

- In a US drawing the tiles are larger, and that step is (+1, +0.5) in.
- Every tile takes that step from the place where its roads meet: the middle of the box, but for the corners and the elevated
  roads.
- A tile has no connection point, and two tiles that meet make no connection.
- Corner 1 flipped left to right and Corner 2 flipped top to bottom give the other two corners of a ring.
- The center line runs on over a joint. Tiles resized by the same factor still meet.
- A road meets a road of its own width. The elevated roads and the pedestrian bridge meet only tiles of the same shape.
- One way is 0.8 in wide in a US drawing, where the other wide roads are 1 in. It meets only another One way there.

## Parking strips

The parking strips of Parking and Roads are drawn from their stalls: the **Stall width**, **Stall length** and **Stall angle** of
their Shape Data, and for a radial strip its **Curve radius**. A strip that is pulled longer holds more stalls, never wider ones,
and a stall that does not fit wholly is not drawn. An edit of one of these rows draws the strip again in one step of undo, and the
handle of a radial strip sets how many stalls it holds. The connection points move with the stalls. The lines are formulas in the
shape, so they follow a resize and stay through a save. A strip of more than 100 stalls draws the lines of the first 99 and one
at its end, and its words give the true number. A drawing that an earlier version made keeps its strips as they were.

## Connection points of built-in shapes

A connection point of a built-in shape stands where its page has it on a drawing where the shape has its true size, as a share of
the shape's size, on a page of any scale. The legs, openings and ends of the Junction, Tee junction, Y junction, Miter bend,
Offset transition and VAV box of HVAC Ductwork are drawn to their points. A Miter bend drops flipped top to bottom.

Some shapes stand for a real thing, such as a street. DiaCraft places their connection points as shares of the shape's size,
and not at a distance worked out from the thing's real size. This is a choice: a line glued to such a point ends at the same
place of the shape on a page of any scale. Most of these points are on the shape. Some points of a parking stall stand off
it, as their specification has them. The points of a parking strip follow its stalls instead, and some of them stand off its
lines. A drawing from another program keeps the points that its file holds.

The curbs, the islands and the curved road of Parking and Roads are drawn so that their points stand on them. In the current
stencil, the two centre islands have grass inside a stripe, and the two end islands are hatched. The older curbs and the older
Intersection have no handles.

The points of the furniture and plan shapes, such as a Base corner, a Corner surface or a Curved panel, stand where those
shapes have them at their true size, as shares of the shape's box. A second piece that joins there fits the first one. A few
stand beside the figure, such as the one above the first sink. A dropped Track 45 deg. is mirrored, and its points with it.

The diagram, pipe and process shapes, such as a Matrix, a Block Arrow or the Elbow 90 of Pipes and Valves, have their
connection points where their stencil pages have them, as shares of the shape's box. Some of these points stand off the figure,
such as the one at the corner of a Venn set. A line glued to such a point ends there.
The elbows and curves of the pipe, road and metro stencils run from one of their two points to the other.
A UML Package has its tab on top of its box, with its name in it: the whole box is the body that takes its members, and the
points of its upper side stand on it.

## The catalogue of a master

A built-in master carries more than its figure: its sizes, Shape Data, menu rows and the words of its labels. The Basic
Flowchart masters that serve a reference master hold them, and each stencil adds its own. No size, data row, menu item or
prompt is invented for a master whose stencil has not been specified.

* **The two sizes** of each of the fourteen masters that are not marked extra, a US one in inches and a metric one in
  millimetres. Process, Decision, Subprocess, Document, Data, Database, External Data and Custom 1 to 4 are 1 by 0.75 inch and
  25 by 15 mm. Start/End is 1 by 0.375 inch and 25 by 10 mm. The On-Page Reference is 0.375 by 0.375 inch and 9 by 9 mm, and the
  Off-Page Reference 0.5 by 0.5 inch and 12 by 12 mm. Neither is the other rounded: the metric master holds 25/25.4 and 15/25.4
  inch with every digit and shows millimetres. The nine extra masters have one size.
* **Arrow Shapes and the lanes** have two sizes too. Simple, Simple Double, Modern, Flexible, Notched and Striped Arrow are 1
  inch long on a US page, the three multi-line arrows 1.118 inch, and the arrows with a box 1 by 1 inch. The Swimlane is 10.5 by
  1.25 inch and the vertical one 1.5 by 10.5 inch. The other arrow masters have one size.
* **The US sizes of the other stencils** were read on a blank US page and stand in one table.
  A row gives a master's size on a US page, the way from the begin of a line to its end, and the scale of its master
  page. It wins over any other US size. `cargo xtask stencil-tables` makes the program's table from it, and
  `crates/engine/src/stencil/model/us_sizes.rs` is the one place that reads it.
  - The text size, the margins and the figure's fixed lengths are the metric master's. A control handle in the box starts at the
    same place of the box on both pages.
  - A label under or over the box, and a handle outside it that keeps a distance, stand as far from the box as on a metric page.
    Names the masters where they go with the box.
  - The parking stalls, the parking strips and the road junctions lay themselves out from their Shape Data, which is in feet on a
    US page. A stall is 8 by 16 feet, its list of widths holds 8, 9 and 10 feet, a radial strip stands on a curve of 100 feet, and
    a junction has roads of 20 feet with corners of 15 feet. The words under a stall or a strip are in feet and inches.
  - The size that a duct of HVAC Ductwork shows is in millimetres on a metric page and in inches on a US one, to the sixteenth,
    with no unit on either, as `24 x 24`.
  - The radius of the parking islands, the curbs, the rounded driveway and the curved road is in whole feet there: 5 feet for
    1500 mm, 2 feet for 600 mm and 15 feet for 5000 mm. Their figures follow the radius on both pages.
  - The width of a line in the table is the distance between its ends, so a callout and a grid line are as long as they were read.
  - About 350 masters keep their metric size on a US page, and the table says why in a word. `code`: the size stands in the
    figure's code. `figure`: the figure is drawn for other proportions. `reading`: what was read is no size on paper.
* A drop uses the size of the units of **the page it is dropped on**. That is metric when the unit the page's
  drawing scale shows (`DrawingScale`'s `U`) is `MM`, `CM`, `M` or `KM`, else the unit its page scale shows, else US. A drawing
  begins with a US page. `shape.drop`, `connector.autoconnect`, `shape.change` and the window's drag preview take the same rule.
  `stencil.list`, `stencil.quick` and `stencil.search` answer the size for the page named by `page`, else the drawing's first
  page that is not a background, else US.
* Each of the two sizes is a master of its own in a drawing, with its own `BaseID` and `UniqueID`. A drawing
  with a page of each kind holds both, each reused by later drops on its pages. **A drawing an older version made keeps its
  master and its shapes**: a later drop of a master whose sizes changed copies the current master beside it, and the old one is
  not rewritten. A drop of a master with one size uses the drawing's own master while nobody changed it. The drawing's
  edits of its master, such as a label or alt text, stand for every shape of it. A later drop brings the stencil's master beside it.
  - The second group of the `BaseID` tells the two apart: `0001` US and `0002` metric. A master that had one size and got a US one
    from the table keeps its identity, with `0000`, for the metric size, which did not change. Its US size has `0001`.
  - So a US drawing made before a master had its US size holds the shape at the metric size, and a later drop of the same shape is
    another size beside it. AutoConnect and Change Shape work from either.
* **Shape data.** The twelve main masters, Process to Custom 4 but the two references, hold seven rows in this order: `Cost`
  (currency), `ProcessNumber` (number), `Owner` and `Function` (string), `StartDate` and `EndDate` (date), and `Status`. `Status`
  is a variable list whose items are an empty one, Not Started, In Progress, Completed, Deferred and Waiting on Input. The Shape
  Data commands handle them as any rows. No default value and no prompt is known, so a dropped shape holds none: an empty text,
  an empty amount and a date never set (a plain 0, which shows nothing).
* The twelve main masters hold three `Actions` rows. `Row_1` (Properties, whose `Menu` text `%Properties` puts it
  at the bottom) holds `DOCMD(1312)` and opens the Shape Data window. `SetDefaultSize` (Set to Default Size) and
  `ResizeWithText` (Resize with Text) are `Invisible` on a fresh drop, as the reference application's are. When they show is
  not known, and neither holds an `Action` formula.
* The On-Page Reference holds Properties alone. The Off-Page Reference holds Outgoing (ticked), Incoming, Circle, Arrow and
  Properties; each of the first four chooses the shape's form and ticks its own row.
* **Words of a master.** A master's name is keyed by its id in the one name table of stencil names. The words that table lacks
  have keys of their own: `master.<master id>.data.<row>.label` and `.prompt`, and `master.<master id>.action.<row>.menu`. Keys
  hold ids and row names, never a displayed word, and no table translates them. The catalogue writes no master `Prompt`. A saved
  stencil gives each master its authored alt text as its prompt, else its name, and a file's own `Prompt` and alt text stand.
* Our rule. A master's shape holds the `Character`, `Paragraph` and `Tabs` rows that its own words use, and no
  others. The reference application shows words in the last such row, whether they name it or not. Words that use more than one
  row begin with the mark (`cp`, `pp` or `tp`) of the row they begin in.
* **Not known**, and said in words by the master's description: the rows' default values and prompts, and when the two resize
  rows show. Nor are what Resize with Text does, what each control handle does, or the theme's colours.
* **Saved and read again.** A US and a metric Decision, edited and saved as `.diacraft`, `.vsdx` and `.odg`, keep their size,
  connection points, seven rows with types, choices and values, and three menu rows. They stay editable through a second save.
  In an `.odg` the rows and the menu are DiaCraft's own data, which other programs do not read.
* An `.odg` reads some lengths back in other units, equal in length. A metric Decision's local pin and geometry cells come back
  shown in inches, and so do the `Width` and `Height` a save into the file added. Its connection points come back as they were.

**The dialog of a person's drop.** A built-in master may declare one dialog for a drop: the Shape Data card for
named fields, the line options of the Format Shape pane, or a dialog of its stencil's.

* The window opens it after a drag from the Shapes window and after a master dropped on an AutoConnect arrow. After Ctrl+Enter
  it opens one dialog, for the first inserted shape that declares one. A copy or a join opens none.
* With no declared dialog, the window asks for the fields marked Ask on drop, after an AutoConnect
  drop and after a person's copy too.
* A dialog that waits is not replaced. Cancel keeps the dropped shape as it fell and records no step.
* `shape.drop`, `connector.autoconnect` and `shape.run_action` open nothing: a program sends the command the dialog sends.

The menu rows of a built-in master, and what choosing one does, are on [the shapes page](shapes.md).

## The words of a routed connector master

A built-in connector master that a route may lay (its `ShapeRouteStyle` is not 16) holds its words in a block as large as
they are. `TxtWidth` is `MAX(TEXTWIDTH(TheText),5*Char.Size)`, and `TxtHeight` is `TEXTHEIGHT(TheText,TxtWidth)`. On the
signal lines of Instruments and the lines of Pipelines the least width is `8*Char.Size`. So a label has the lines that a
person typed, and no word is cut on a short line.

The Dynamic connectors of TQM and Work Flow Diagram and Drill Down's Pivot connector stand their words at the middle of the
connector. A figure along a line that nobody routes keeps the block of its spec. A connector of an older drawing keeps the
master that it holds.

## The words of the work flow loops

**Work flow loop 1** and **Work flow loop 2** of TQM Diagram Shapes hold three words, and each has its own text: one in the
middle of the loop, one left of its box and one right of it. A side word stands at half the height, in a block whose inner side
is on the box's side. At the size the master drops at, the block is 12 mm wide in a metric drawing and 0.5 in wide in a US
drawing. It grows and shrinks with the shape.

## Off-page references

**A reference linked to another page.** `shape.link_off_page` links an off-page reference to another page of the
drawing, and to a second reference there, in one undo step, Link Off-Page Reference. The first shape keeps its place and its text.

* **The references** are the Off-Page Reference of Basic Flowchart, Audit Diagram Shapes, Process Improvement Flowchart
  Shapes, TQM Diagram Shapes and Work Flow Diagram Shapes, the off-page connector of SDL Diagram Shapes, and the three Off-Sheet
  Labels of Process Annotations. The connector of the web site map stencils is not one.
* **The page.** Give `to`, the `ID` of a page, or `new_page`, the name of a page to make, not both. The page made goes right after
  the page of the shape and is set up like it, with its background page. For a shape on a background page it goes after the last
  page.
* **Refused**, with nothing changed:
  * a shape that is no off-page reference, and a shape on a locked layer;
  * as `to`, a page that is not there, a background page, or the page of the shape;
  * a `new_page` that `page.add` refuses;
  * `partner` and `links` both false with `to`. With `new_page`, both false only make the page.
* **The second reference** (`partner`, default true) is the same master, dropped as `shape.drop` drops it, at the same place on
  its page. A place that would leave part of it outside the page is moved in until the whole shape is inside. It takes the
  matching form: Outgoing gives Incoming, Incoming gives Outgoing, Circle and Arrow stay. An Off-Sheet Label has no form. The
  second shape has the size of the master, whatever size the first one has, and no text unless `same_text` is true.
* **The links** (`links`, default true) are rows of the Hyperlink section, as `hyperlink.add` makes them. With a second
  reference, each of the two gets a row to the other: the page's name, a slash and the shape's name, or `Sheet.<ID>` where the
  name does not find it. Without one, the shape gets a row to the page, and nothing is written on that page. A row that goes
  there already is not added again.
* **The pair** (`same_text`, default what `partner` is; true with `partner` false is refused). The second reference takes the
  text the first one shows, as plain characters in its own look. Each of the two gets the row `User.DiaCraftTwin`, which marks
  the pair: its `Value` is the constant `<page ID>/<shape ID>` of the other one. What the pair does.

**Two references with one text.** When an edit changes the text of one shape of a pair, the other shape gets the same
characters in the same undo step. The command does not matter, and the step keeps its name. Undo and Redo change both.

* **Two shapes are a pair** while each names the other in `User.DiaCraftTwin`. A row that names no shape, the shape itself or a
  shape that does not name it back makes no pair, and so does a row with a formula or another text. The master does not matter.
* **A pair of a VSDX drawing** may come from the reference app. Each shape then holds its unique id in `User.OPCShapeID`, that of
  the other's page in `User.OPCDPageID` and that of the other shape in `User.OPCDShapeID`. Letter case does not count. The
  `TheText` cell of the edited shape, or of its master, must call `RUNADDONWARGS("OPC","/CMD=3")`. DiaCraft looks for the call
  and never runs it, and keeps the rows, ids and call. A pair by `User.DiaCraftTwin` counts first.
* **What goes over** is what the text shows, a field as its result. The other shape keeps its look: all the characters take the
  format its text starts with. A change of format alone goes nowhere.
* **A field that reads a cell** goes over when an edit changes that cell. A field that changes by itself, such as a date or the
  page's name, is no edit.
* **Both changed in one edit**, to different texts: the shape on the page that comes first gives its text, and on one page the
  shape with the lower `ID`.
* **A locked partner**, by `LockTextEdit` or by its layer, keeps its text, and the edit goes through. The answer says "The
  matching reference on Page-2 is locked, so its text was not changed." in `says` and in `follow_notes`
  ([FOLLOW-NOTES](README.md)). The next edit tries again.
* **The pair goes along** when a shape moves to another page (`shape.transfer_page`) or takes another `ID` (`shape.change`): both
  rows name the place it goes to, in the step of that edit. A pair by unique ids gets the two `User.DiaCraftTwin` rows when a shape of
  it moves to another page.
* **The pair ends** when one of the two, its page or its row is deleted. A copy, however it is made, is in no pair.
* **The cost.** An edit asks only for the partners of the shapes whose text it changed, once for each shape. Unique ids are looked
  up in one index, made for the first shape that needs it. A drawing with no pair is asked nothing.

**The window's dialog and the double click.** After a person drops an off-page reference (a drag, a click
that places a tile, Ctrl+Enter or a drop on an AutoConnect arrow), the window opens the **Off-Page Reference** dialog. A paste,
a duplicate and a program's `shape.drop` open nothing, and the menu has no row for the dialog.

* **Connect to** is **`New page`**, chosen, or **Existing page**. Under `New page`, the box **Name** holds the name the next page
  would have. Under Existing page is a list of the pages that are not backgrounds and not the shape's own, with the next page
  chosen. The box or list of the choice not taken is greyed. With no other page, Existing page is greyed, and its tip says "This
  drawing has no other page."
* Three boxes: **Put an off-page reference on that page**, ticked; **Keep the text of both shapes the same**, not ticked; and
  **Link the two shapes**, ticked. The tip of the second box is "Turn this on when both references should always show the same
  text." With the first box cleared, the second is off and greyed, and the third reads **Link this shape to the page**. Ticked
  again, the second holds what it held.
* **OK** sends one `shape.link_off_page` and folds its undo step into the drop's, so that one Undo gives the page as it was
  before the drop. A program that edits while the dialog is open keeps the two steps apart. A refusal stays in the dialog, in
  the engine's words. The view stays on the page of the drop, with the shape selected.
* **Cancel** and Escape keep the shape as it fell, with no link and no more steps. The dialog goes away with its shape or its
  page. While another card is open, nothing opens.
* **A double click** on a reference with a link to a page or a shape of the drawing that is there goes to it, as Ctrl+click
  does, with the other shape selected and in view. A reference inside a group is reached the same way. With no such link, the
  text opens. F2 and Edit Text always open the text. Presentation Mode is as it was.

## Stencil families

A **family** registers a batch of built-in stencils in one table: its stencils, their display names, its series, what it knows
of masters, aliases, search words and a finisher. Adding any of them edits no shared table. The series bands are 256 to 279
(core Flowchart), 280 to 319 (work flow), 320 to 351 (General) and 352 to 383 (connectors, callouts and galleries). A series or a
GUID used twice fails a test.

* **What a master's entry says**: its sizes, its Shape Data, its menu rows (`Invisible`, `Disabled` and `Checked` as separate
  cells), its `User` rows, its layers, its connection-point rule and what is not known. Sizes are a US and a metric **variant**,
  each a master of its own, or sizes **observed** that make no variant. A `User` row holds a text, a formula, or the width or
  height the master is built at. A drop puts the shape on the layers of the entry (in
  [page.md](page.md)).
* **Only a variant pair makes another identity**: metadata alone changes no GUID. A listing gives observed sizes as `observed`,
  apart from `variants`.
* A `User` row that holds the width or height the master is built at holds
  `<length>*IF(DropOnPageScale>0,DropOnPageScale,1)`: the length on the master's paper times the factor a drop beyond the range
  of eight writes. A dropped shape keeps its default size on paper at every drawing scale. A resize leaves the row, and a value a
  person types replaces the formula. A family scales any other length it writes in a `User` formula, its finisher or a member's
  cells.
* **The finisher.** A family may change every master it owns as the master is built: geometry, connection points,
  sections, locks and members. It runs after the dress and the catalogue's rows, and before string units and value settling. A
  formula it writes is settled with the rest, and the result is held to a master's caps. A master whose finisher makes members
  drops as a group, at the size of the page's units, and so does a connector with a variant pair.
* A master is also found by the names a family keeps for it: an imported or former display name, which is also a
  search word, or a former id. An alias holds everywhere or in one stencil, and one held for a stencil finds nothing outside it.
  A saved Quick Shape under an alias is read.
* A lookup tries the shown ids and names, then the aliases, then the hidden masters. A key of more than 128 bytes names nothing
  and is never cut.
* A family may keep former or reference titles of a stencil, compared as a master's name is (128 bytes at
  most). `stencil.open`, `stencil.close`, `stencil.quick` and its changes, `window.stencil` and a template's stencil list take
  one. So does the `stencil` of `shape.drop`, `shape.change` and `connector.autoconnect`.
* A title is **input only**: no listing, search or saved data holds it. A title two stencils are given names neither, and an
  unknown one is refused as an unknown id is. No drawing import reads a stencil's title.
* A stencil may stand in more folders. It is the same stencil by any path, listed, searched and opened once,
  and More Shapes shows it in each folder. **Arrow Shapes** stands under Flowchart and under Business > Business Process.
* A stencil may list a master another stencil defines, and its own, in an order it names. It is one definition,
  one identity and one master in a drawing. What differs in the listing stencil is the membership's: layers, observed sizes,
  unknown fields and the cells the dropped instance holds of its own.
* `shape.drop` with that `stencil` writes the membership's cells, and the window sends it for such a tile. `connector.autoconnect`
  and `shape.change` write none. A search lists the master under each stencil that lists it, and a drawing's masters name the
  home stencil.
* **Hidden masters.** The default Quick Shapes and the AutoConnect strip take no hidden master of a built-in stencil, and
  `masters_total` counts the masters a person sees. A choice a person saved stands as it was.
* **Effects and drop dialogs.** A menu row may declare an effect of DiaCraft's own, and a master
  the dialog of a person's drop. Many stencil families declare menu effects, and some a drop dialog, such as the
  bed of the garden stencils.

### The figures of the dimensions

The masters of Dimensioning - Engineering and Dimensioning - Architectural show what they measure by where their lines and
arrowheads stand. The handles below are counted from 1, as `shape.controls` lists them by name (`Row_1`).

| Kind | Figure | Handles that shape it |
|---|---|---|
| Horizontal, Vertical, Aligned even, Aligned uneven | two extension lines, each as long as the way from its end to the line, and a line between them, with an arrowhead inside each end | 1 (2 of the uneven form): the height of the line; 2 (3 of the uneven form): the place of the number |
| Horizontal outside, Vertical outside, Aligned out even, Aligned out uneven | two extension lines, and an arrowhead outside each that points in, on a tail of 4 mm | the same |
| Horizontal baseline, Vertical baseline | one extension line at the begin and a dimension line over it to each end that shows | 1 to 3: the ends of the second to the fourth line; 4: the height of the first line; 5, seen with the second line: the height of that one |
| Ordinate horizontal, Ordinate vertical | a leader at the end, from the height of the value to 4 pt short of the end | 1: the height of the value; 2, hidden: the bend, half way along the leader |
| Ordinate multi-horz., Ordinate multi-vert. | such a leader for each end that shows, all from one height | 1 to 3: the ends of the second to the fourth leader; 4: the height of the values |
| Radius | a line from the center, marked by a small cross, to the end, and level to the number, with an arrowhead at the curve | 1: how far the curve is from the center |
| Radius outside | the cross, and a leader with a level shoulder that points at the curve from the end | the same |
| Arc radius | the line of a radius, and 30 degrees of the arc through its arrowhead | the same |
| Diameter | the cross, and a line from the far side of the curve to the end, and level to the number, with an arrowhead at the curve on each side of the center | the same |
| Diameter outside | an arrowhead on each side of the curve that points in, on a tail of 4 mm and on the line from the end | the same |
| Angle center, Angle even, Angle uneven | two legs from the begin and an arc between them, with an arrowhead at each end | 1: the second leg; 2: the place of the number; 3: the radius of the arc |
| Angle outside | the two legs, and an arrowhead outside each that points in along the arc | the same |

* **A radius and a diameter measure from the begin, their center, to their handle**: `R 5.00` and `Ø10.00` after a
  drop on a metric page. The end carries the number, and to move it changes no value. What marks the curve stands as far from the
  center as the handle, on the line to the end. One of an earlier release measures to its end.
* **The arc and the value of an angle read one row**, `User.AngleValue`, so they agree. Below 5 degrees the legs show alone.
* The legs of Angle center reach the arc, and go on to what they measure where that stands farther out. Those of Angle even and
  Angle outside are a tenth longer than the arc's radius. The second leg of Angle uneven is half as long again as the radius,
  and longer where its handle stands farther out.
* **A further dimension of a baseline or a multi-ordinate shows only while its handle stands past the end of the first**, on the
  way from the begin to the end. Then its line, its extension line and its own number show. After a drop the three handles lie
  half way along the line, one on the other, and one number shows. A handle between the ends, or left of the begin, shows nothing,
  and its length is measured all the same (`User.Length2` to `User.Length4`).
  * A handle that was never moved stays half way along when the dimension gets another length. One that was moved keeps its
    distance from the begin, so a longer first dimension hides it, and a shorter one shows it again.
  * Each line has the level of its handle, whatever its length. With the second handle back between the ends, the third level is
    empty and the fourth line stays where it is.
  * The distance between handles 4 and 5 is the distance of all levels: 6.35 mm after the drop. Handle 4 takes all lines and
    handle 5 along.
  * The numbers stand on a white ground. The number of a baseline has its lower edge 2 pt above the middle of its line, or stands on
    it (see the US page below). The numbers of a multi-ordinate are 8 pt. Each stands beside the place where its leader
    begins. Those of the horizontal one are level and those of the vertical one read from below. Two leaders that stand nearer than
    a number is wide move no number.
  * The shape is a group of its figure, the first number and three members, one for each further number. A click takes the whole
    dimension (`SelectMode` 0), and typing on it writes beside the first number, whose field stays. Ungroup passes it over (`LockGroup`).
  * A baseline or a multi-ordinate that a drawing holds from 0.3.0 or before keeps its figure and its one number.
* **The dimensions that measure along the page stay level, or plumb, between ends at two heights**: Horizontal, Vertical, their outside
  forms, the two baselines and the four ordinates. They do not turn with their ends (`Angle` is guarded at 0 or 90 degrees). The line,
  or the numbers of an ordinate, stand at their height over the begin, whichever end is the higher one. An extension line of its own
  length goes from each end to the line, up or down, to the right or to the left.
  * The first handle sets how far the line is from the begin. The end moves along the page without it, and the line stays.
  * A moved shape that an end is glued to takes that end along, and the line stays level. Where it takes the begin along, the line goes
    with the begin.
  * A dimension in a group that is turned is level in the group and turns with it.
  * Two ends straight over each other measure 0, and the two extension lines are one.
* **An ordinate has a leader of its own for each number, and no line to its begin.** It is square to the dimension. It begins at the
  height of the numbers and stops 4 pt short of its point, below one that is higher than the numbers and above any other.
  * The number stands to the left of the leader of a point that is higher than the numbers, and to the right of any other. On a
    vertical ordinate that is below the leader of a point farther to the left than the numbers, and above any other.
  * A point near the height of the numbers has its leader too, a short one that may turn back on itself. At that height itself it
    ends 4 pt above the point.
  * The points of the further leaders of a set stay at the height of their handles, whatever the height of the end.
  * An ordinate whose end is to the left of its begin, or below it, says so with a sign: `-10.00`. So do the further numbers of a
    set there. Every other dimension says a length, which has none.
  * The first handle of a single ordinate may stand beside its end. The leader then goes from it square to the height of the second
    handle, along to the end, and square again. The second handle moves that height alone.
* **A dimension that measures along an axis of the page is mirrored, and does not turn over, when its end passes its begin**
  (`FlipX`, a formula of the ends). Its lines and its number stay on the side they were on, and the number stays upright. These are
  the ones that stay level. All but the ordinates are locked against turning and flipping. Every other dimension turns with its ends. A
  dimension of an earlier release turns as it did.
* **The number of a straight dimension stands above its line**, its lower edge 2 pt from the line, along which it is turned. That of an
  outside form stands level with the arrowheads and ends 12 pt before the begin. Where the dimension is mirrored, that is 12 pt before
  the end that is the left one then, or the lower one. It has a white ground, and the line goes through
  whole. Its handle stands under it on the line, or on the number of an outside form, and moves it. **Reset Text Position** puts it
  back, and it goes with the line again.
* **The other numbers.** That of a single ordinate stands beside its leader, at the first handle. That of a radius or a diameter starts 5 mm past
  the end of its line, at the height of that end. That of an angle stands on the line that halves the angle, 16 pt beyond the arc,
  and goes with the arc; that of Angle outside stands beside the second leg. The second handle of an angle moves its number.
* **On a page in US units** the dimensions of both stencils have the sizes and the handles of the reference application's US
  stencils. A straight one is 1 in long with its line 0.25 in up, and an outside form is 0.5 in long. A radius or a diameter is
  0.75 by 0.75 in, and an angle 1 in long. The page's units decide at the drop. Dimensioning - Architectural holds
  masters of its own for the ten straight ones, which differ from Engineering's on a US page:

  | On a US page | Dimensioning - Engineering | Dimensioning - Architectural |
  |---|---|---|
  | the number of a straight dimension or a baseline | on the line, in its middle, level on the page | above the line and turned along it, as on a metric page |
  | the number of an outside form | before the begin, level on the page | before the begin, turned along the line |
  | the ends of the dimension line | arrowheads | slanted strokes |

  On a metric page the two draw alike. A drawing with one dimension of each stencil holds two masters of one name.
* **The page default.** The dimensions of a page have one precision, one unit and one units display, whatever their
  stencil. The `User` rows `LPrec`, `LUnits` and `ShowUnits` of the page hold them, as places in the lists of the Shape Data rows
  from 0. The reference application uses the same rows.
  * The first dimension of a page brings the rows, in the step of its drop: two decimals in the page's unit, not shown. On a page in US units
    one from Dimensioning - Architectural brings feet and inches. Centerline, Special characters and the angles bring none.
  * **Set As Page Default** writes the precision, the unit and the units display of the shape there, and every dimension follows
    at once. One with a Precision, Units or Units Display of its own keeps that.
  * **Revert To Page Default** takes the shape's own Precision and Units Display away, so that it follows the page. It leaves
    Units, and does nothing where Units names another unit than the page's.
  * The Room measure of Dimensioning - Architectural follows in its precision. It takes the unit after its own Set As Page Default
    or Revert To Page Default.
  * The angles have a default of their own for their precision, in `User.DiaCraftAnglePrec` (ours).
* **Feet-Inch** writes a length to the nearest sixteenth of an inch, with the fraction in its lowest terms: `12'-3 1/2"`, `8'-0"`
  and `1/2"`. Precision and Units Display change nothing there. The other units have the marks `in.`, `mm.`, `cm.`, `m.`, `km.`
  and `mi.`, and a page in feet and inches shows `12ft 0.00in`.
* The extension lines start at the two ends of the shape, so they touch what the dimension is glued to.
* Arrowheads, tails, the cross and the shoulder keep their size on paper at every drawing scale.
* No place is worked out by a division, so a dimension of no length and an arc of no radius draw without an error.
* **Extension Lines...** on Horizontal, Vertical, Aligned even and uneven, their outside forms and the four angles sets the shape
  data row `ExtensionLines` (`shapedata.set` sets it too). A straight dimension shows Both, End only, Begin only or Neither;
  begin and end are the shape's own, however it runs. The extension lines of an angle are its two legs: 1st extension only
  shows the leg along the line of its ends, and 2nd extension only the other. The dimension line or arc, the arrowheads and the
  value stay. The figure reads the row, so a saved `.vsdx` shows the same. Baseline, ordinate, radius and diameter dimensions
  keep the row hidden and draw nothing by it. A dimension of an earlier release keeps its two lines, and the item cannot be
  chosen on it.

### The lifelines and the activation

**Object lifeline** and **Actor lifeline** of UML Sequence are one figure. `User.ShowActor` chooses the head, a box or a stick
figure, and `User.ShowDestruction` shows a cross of 5 mm with its middle at the stem's lower end. The menu items **Actor** and
**Show Destruction** turn these cells. A name in a box wraps in it, and under the figure it is one line.

* The stem ends at the height of the handle with the tip **Make the lifeline longer or shorter**, the `Row_1` control. The
  handle moves along the upright only, and keeps its distance from the box's lower edge when the shape is resized.
* Point `k` of the 100 (from 1) is 0.25 `k` inches below the box while the stem reaches that far, else at the stem's top. A
  glued line follows its point.
* Pair `j` of the 102 points of an **Activation** (from 0) is 0.25 `j` inches below the bar's upper end while the bar reaches
  that far, else at that end. One point is on each long side.
* A lifeline or an activation that a drawing holds from 0.3.0 or before keeps its figure and its points. The two menu items of
  such a lifeline cannot be chosen.

## Dropping a master on a page of another drawing scale

A master carries a drawing scale of its own on its page sheet, `PageScale` over `DrawingScale`, and the page it is dropped on
carries another. A master built into DiaCraft is drawn at 1:1, unless its stencil is in
[the scale table](#the-scale-of-a-built-in-master). A master of a stencil file has the scale its file gave it.

**Whether a sheet has a scale.** The `DrawingScaleType` of a page or of a master's page sheet says it. A sheet
of type 0 has no scale: a drop or a paste counts it as 1:1, whatever its `PageScale` and `DrawingScale` say. A sheet of any other
type has the scale of those two cells, also at 1:1. A sheet that holds no type has a scale when its two cells differ.

* Drawing and measuring a page read the two cells alone. So a page at 1/4 in = 1 ft whose type is 0 is drawn at that scale, and a
  Rectangle of 1.5 by 1 inches dropped on it stays 1.5 by 1 inches of the drawing.
* The rule for a sheet with no type is ours. A blank drawing made here holds none. Neither do the masters built into DiaCraft, but
  for the metric Monitor of Office Equipment (Classic), which is drawn at 1:1 and has a scale.
* A shape of a page of type 0 made into a master gives one that holds the page's two scale cells and the type 0. Dropped back on
  that page it has the size and the `DropOnPageScale` the shape had.
* `page.scale` and Page Setup write the type of the scale they give a page, and so does a template. A scale read from an `.odg` or
  a draw.io file, which name no type, is a custom one (3).

**The range of eight.** *r* is the master's scale over the page's, and *k* the greater of *r* and 1/*r*. A drop is **beyond the
range** when the master or the page has no scale and *k* is above 8. Any other drop is **within the range**, so one between two
scales always is.

| The drop | Written on the shape | Text size, line weight and other constants |
|---|---|---|
| Within the range, the master and the page both with a scale | Nothing: the shape keeps its real size, and its `DropOnPageScale` reads as the master holds it (1 for most) | Nothing |
| Within the range, one or both without | Nothing: the shape keeps the master's size in drawing units, so on paper it is the master's divided by *r* | Nothing |
| Beyond the range | `DropOnPageScale` = what the master holds times *r* (a plain value with all its digits, no unit), and `Width` and `Height` the master's times *r*, so on paper it is the master's size | Nothing: never written |

**A formula that measures words or reads the page** (`TEXTWIDTH`, `TEXTHEIGHT`, `ThePage!`) is worked out again on every drop on a
page whose scale is not the master's, within the range too. Words are as large on paper on every page, so a label sized by them
takes more or fewer drawing units. Only the results of the formulas change: nothing more is written than the table says.

**Every way of dropping follows it**: `shape.drop` from the window, the command line, the control channel and MCP, a stencil
file's master, a one-dimensional master, a group master and a master of several top-level shapes. So do the shape AutoConnect
drops, the master a template puts on its first page, and the window's ghost. **A paste follows it too**.
A move or copy to another page follows it as a paste does. Duplicate, a move within a page and Change Shape do not, and keep
the cells a shape has. A later `page.scale` changes no shape's cells. One undo step takes the drop back whole.

* The edge is eight inclusive, and a relative 1E-9 above it still counts as within. So a master with no
  scale is within the range on a page at 1:8, also where the division gives a hair more than 8. A ratio that is not a finite
  number above 0 is within.
* A master with a scale keeps its real size on a page with a scale, however far apart the two scales are,
  and nothing is written. So a door at 1:100 on a plan at 1:1000 stays 900 mm wide. A page at 1:1 has a scale too when its type is
  1 to 5.
* A size cell that a `GUARD` protects stays inherited and is recalculated. So does one the shape's lock
  keeps: `LockWidth` or `LockHeight` set and the cell a formula, as the height of a group of compartments, which a resize keeps
  too. A plain value or an unguarded formula is replaced by the scaled value, as a resize replaces it. For a one-dimensional
  master only a plain `Width` or `Height` is replaced, and a `Width` that is a formula of the ends follows them.
  - A size that is a `BOUND` keeps its formula, as it does in a resize. The lengths written out in it, the number it holds and its
    limits, are taken times *r*. One that reads `DropOnPageScale`, as the height of BPMN's Text Annotation does, says its limits
    itself, so only a number it holds is taken times *r*.
* **DROPSCALE-1D-1.** A one-dimensional master's ends lie along its direction, its length times *r* apart, centred on the drop
  point. Its `Width` follows the ends by its formula, and `DropOnPageScale` is written beside them.
* The members of a group follow its size, and no member holds a factor of its own.
  - Most follow by the formulas they hold, such as `Sheet.<group>!Width*0.4375` or `Sheet.<group>!DropOnPageScale`.
  - A size, a place or a line's end that a member holds as a plain number goes by the stretch of its group, at every depth, as a
    resize of the group takes it. A group made in DiaCraft holds such numbers for a drawn shape, a
    turned shape and a line. A member set to Reposition only keeps its size.
* A master of several top-level shapes drops as a group whose frame is the master's times
  *r*. Each member that stands for a top-level shape is written in the same way: its pin in the frame or the ends of a line, and
  its `Width` and `Height`. It also gets a `DropOnPageScale` of its own, what that shape holds times *r*. The members of those
  follow. The offsets of the members from the group's local pin are the master's times *r*, and the
  arrangement keeps its look on paper.
* A `PageScale` or `DrawingScale` of the master's page sheet or of the page that is absent, 0, negative
  or not a number reads as one inch, each by itself. The cells are kept as they are.
* A paste follows the same rule as a drop, and so does a move or copy to another page
  (`shape.transfer_page`). The page the shapes were copied from stands in the master's place: *r* is its scale, as the copy holds
  it, over the scale of the page pasted on.
  - Within the range nothing is written, and the shapes keep their drawing units. Beyond it each top-level shape is written as a
    drop writes an instance, and its members follow.
  - On a page of another scale, within the range and beyond it, a formula that reads the page's scale (`ThePage!`, the width or the
    height of words) is worked out again, as a drop works it out. So the figure of a symbol drawn for paper stands as a drop there
    stands it.
  - The middle of each shape and the free ends of a line go to *r* times where they were, so the whole keeps its look on paper.
    Text sizes and line weights stay. A connector stays glued to the shapes pasted with it, and is routed again.
  - **A text block that holds plain numbers goes with its shape.** A block moved or sized by hand holds plain numbers that no formula
    ties to the shape. A top-level shape's `TxtPinX`, `TxtPinY`, `TxtWidth`, `TxtHeight`, `TxtLocPinX` and `TxtLocPinY` that hold
    such a number are taken times *r*. So the words keep their place and room on the paper: a word in a block left unscaled would draw
    a letter a line. A formula follows the size by itself. Text blocks of a group's members are not scaled.
  - **What holds other shapes goes with them.** The margin, strip and heading that a container or a structure of lanes is laid out by
    are taken times *r* where they are plain lengths, and so is its heading's text block. A door stays in its wall as far along it on
    paper, and a dimension stands as far from its wall.
  - `DropOnPageScale` is what the shape read before, times *r*. A shape that read 1 gets *r*. A note dropped at 1:48 and pasted at
    1:1 reads 1 again, and its dog-ear is the master's.
  - A place under `GUARD` stays where the paste asked for no move.
  - A clipboard that names no scale is pasted as from a page of the same scale (ours). The shapes of an SVG, a scene or a diagram
    that says none get their size on paper by their own paste. A diagram that Copy as
    draw.io Diagram made of a page with a drawing scale says it (`pageScale` with DiaCraft's mark) and follows this rule. A copy
    that becomes a master is not scaled.
  - Duplicate, a move within a page and Change Shape write no scale. Change Shape's trial drop of the master it changes to is not
    scaled, so the size that [Change Shape](shapes.md) gives is not scaled.
* Changing a page's scale rewrites no shape's `DropOnPageScale`.
* The shape of a master can hold a `DropOnPageScale` other than 1. A drop within the range writes nothing,
  and the instance inherits it. A drop beyond the range writes that factor times *r* as a plain value, as a paste does.
  - A factor that is a formula with no `GUARD`, such as `1+1`, counts as its value. One under a `GUARD` is not written, and the
    size is scaled all the same.
* A ratio that is not a finite number above 0 makes the drop one within the range. So does a written
  size, end, offset or factor that would not be finite or would pass 1,000,000 drawing units. Nothing is scaled and nothing is
  refused, and `notes` says in words that the master was dropped, or the shapes were pasted, at their own size, and why. A paste
  scales all of its shapes or none.

**The least height of a compartment follows the scale.** A compartment is as tall as its text needs,
and at least a least height. The formula takes the factor a drop writes:
`MAX(0.4*IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1),TEXTHEIGHT(TheText,Width))`, inside the member's `GUARD`.

* `Sheet.5` is the group, the master's top-level shape, which holds *r* for a drop beyond the range; no member holds a factor of
  its own. So the least height is *r* times the master's.
* **Three masters have compartments**: UML Class's `data-type` and `object`, and Crow's Foot's `entity-with-keys`. Dropped at
  1:1, 1:20 and 1:100, each is as tall on paper as its master, as is each compartment.
* On paper a data type is 0.96 inches tall, an object 0.8 and an entity with keys 1.5.
* UML Class's `class`, `interface` and `enumeration`, and Crow's Foot's `entity` and `entity-with-attributes`, are lists and have
  no compartments: each of their items is a shape.
* A compartment that its text makes taller is as tall on paper at every scale, for a text keeps its size and its margins
  (4 points above and below the block). The least height decides only where the text is shorter.
* **Within the range, and for a shape no drop scaled**, the group holds no factor and reads the root's, 1, so the least heights
  are the master's. A compartment whose text needs more is as tall as it needs on this page.
* **A drawing whose root holds no `DropOnPageScale`** reads a cell found nowhere as 0, and the `IF` takes 1: such a drawing keeps
  the heights it had. A master a file holds is the file's, with its own formulas.
* A shape changed to one of the three by Change Shape reads the shape's factor, as its text does. A `.vsdx`, `.diacraft` or
  `.odg` save holds the formula, in an `.odg` among DiaCraft's own cells.
* The least thickness of a lane and a phase is worked out in code, on paper, times the page's scale.

**A fixed length of a figure follows the scale.** A built-in shape looks the same on paper as it does at
1:1. Its fixed inner lengths, such as the head of a lifeline, the tag of a fragment, the markers of BPMN, the corner of a
rounded box or the tab of a package, follow the scale. The master writes each as `<length>*IF(DropOnPageScale>0,DropOnPageScale,1)`.

* **Where the factor is read.** A shape of one piece reads its own `DropOnPageScale`; a one-dimensional master holds it beside
  its ends. A member of a group master reads the group's, `Sheet.5!DropOnPageScale`. The top-level shape of a group, which
  holds the group's connection points, reads its own.
* **What is scaled** is a length, in whatever cell it stands. That is a fixed distance in a `Geometry` or `Connection` row, the
  radius of a corner, the height of a tab and the frame of a member. So are the spacing of a row of markers (BPMN's 0.2 and 0.1
  inch) and the margin a container leaves round what it holds.
* A corner or a tab still gives way on a small box: `MIN(0.1*IF(...),MIN(Width,Height)*0.25)`.
* **What is not scaled**: a share of the box, a ratio, an angle, a count, a text block, a text size, a line weight, a line end's
  size and a text margin. These stay on paper at every scale and are never scaled twice. Nor are the figures code makes on
  paper: BPMN's Pool and Lane, and the Cross-Functional Flowchart's Swimlane and Separator. The Pool drops at the master's size
  by the range of eight alone.
* **The masters that change** are 41, besides the three:
  - UML Class: `package` and `note`. UML Use Case: `subject` and `note`.
  - UML Sequence: `lifeline`, `actor-lifeline`, `fragment`, `interaction-use`, `note` and `self-message`.
  - BPMN: `task`, `sub-process`, `call-activity`, `expanded-sub-process`, `intermediate-event`, `data-object`, `group` and
    `pool`.
  - C4: `person`, `software-system`, `container`, `component`, `boundary`, `deployment-node` and `key`.
  - Network Devices: `wireless-access-point` and `comm-link`.
  - Computers and Devices: `desktop`, `laptop`, `tablet`, `mobile-phone`, `printer`, `database-server`, `web-server`,
    `file-server`, `mail-server`, `application-server` and `print-server`.
  - Crow's Foot: `note`. Chen: `weak-entity` and `multivalued-attribute`.
* **Within the range, and for a shape no drop scaled**, no factor is held, and the root's 1 changes nothing. A drawing whose
  root holds none reads 0, which the `IF` turns into 1, so it keeps the lengths it had.
* **Files.** A `.vsdx` and a `.diacraft` hold the formulas, and a shape read from either is worked out by them. An `.odg` holds
  each master with its formulas in DiaCraft's own data, and a shape of one piece read from it holds its own copy of them.
* **A group read from an `.odg`** is its members at their places, shapes of their own. A formula a copy takes from the master
  names `Sheet.5` for the master's group, and the save writes each `Sheet.<id>` as the `ID` of the shape that stands for it.
  That holds in the `Geometry` rows, the sections' flags, the text block and the rows of the text.
* A member's frame that its master gives it is a value in the file's attributes and the master's formula in DiaCraft's data.
  So a group resized after the reopen keeps its markers, tags and inner rings at their lengths. A formula that names a master
  shape nothing stands for is the constant of its value.
* **What is left of the limit.** A group whose own size is a formula of its master, a group of compartments, is read back as
  the box of its members, so its members' frames stay values. A member's own formula of its frame is a value. A shape dropped
  from the master after the reopen is right.

**Where the box lands.** The drop point is where the middle of the box goes. A master's local pin is its own formula and is never
written, so once the sizes are worked out the pin is put where the box has its middle at the point. That holds for a pin at a
corner, a plain local pin, a turn and a flip.

**What reads the cells.** The cells written are worked out as any write is, through the master's formulas too. A connection
point, a geometry row or a size that names `Width` or `DropOnPageScale` has its result, and a constant in a formula stays what it
is. A page too large to recalculate refuses the drop in words and is left as it was.

**The root style of a drawing DiaCraft makes holds `DropOnPageScale` 1**, as the root style of every corpus file does. So a shape
no drop scaled reads 1, and a master's formula that names the cell gives the master's own size.

* **A root that comes from a file is the file's**, and is never given the cell. A VSDX file whose root has none is saved as it
  is, and as `.diacraft` with none. One that holds 1 keeps it, and one that holds another number keeps that.
* An `.odg` has no root style, so the root a reader makes for one is DiaCraft's, with the cell. No save writes the factor into
  the file.
* A drawing an earlier build saved, a `.diacraft` file included, has no cell in its root. It reads 0 where a formula names the
  cell, until a drop beyond the range writes the cell on the shape.

**The answer** holds `drop_on_page_scale`, the factor, only when one was written, and `notes`. `width` and `height` are the shape's
size on paper, so beyond the range they are the master's.

**Files.** A drop saved and read back as `.diacraft`, VSDX and `.odg` has the same `Width`, `Height` and `DropOnPageScale`, to the
bit, and a second save and read changes nothing. An `.odg` states a size for every shape, so a shape dropped within the range
holds its size as a cell there and reads the same number.

**The window's ghost is the shape the drop makes.** The engine drops the master on a copy of the document, which is not changed,
and reads off the shape what `shape.drop` reads: the box's size on paper and the connection points.

* The window draws the ghost at that size, snaps that box and pulls those places, moved with the pointer.
* A master whose drop is no one shape, as BPMN's Pool, has its size by the range of eight alone. So has a drop that cannot be
  made on a copy, such as a full page or a master with no shape.
* **A title block's page-sized master** fills the page when dropped, and its ghost is a plain square 4 inches on paper.
* The ghost is worked out **once for a drag**, keyed by the master, the page and the drawing's revision, and never for a frame.
  A change of the page's scale during a drag is an edit, and makes it again.
* **Over a wall or a side of a room, a door, a window, an opening or a wall fixture is drawn where it will sit**: turned to the
  wall and, for all but a fixture, as thick (`snap::Seats`). The walls and the rooms are read once for a drag, and asked for each
  place of the pointer.
* Otherwise the ghost is the drop on bare paper. A Lane let go over a Pool, a Swimlane or a Separator over its structure, and an
  organization chart position inside another are put in their structure by the release. A bar or a line shows the place of the first
  three, and nothing shows that of the position.
* A master dropped inside a group joins it, when its `IsDropSource` reads 1. Any
  other master lands on the page that holds the group, and the answer of a drop that names the group says why.

## The scale of a built-in master

Floor-plan, site and plant masters stand for real objects and are drawn to scale; plan symbols and drawing aids matter by their
size on paper. **One table per stencil** gives the scale its masters are built at, and is the one place to correct a scale. A
family writes a master's size as its source gives it, and never a scale.

The table holds the 47 stencils of Maps and Floor Plans and the five drawing aids those templates open: Annotations,
Dimensioning - Architectural, Dimensioning - Engineering, Drawing Tool Shapes and Title Blocks. It also holds Rack-mounted
Equipment and five sampled assembly stencils. Each row gives:

* **the metric and the US scale**, each with what it rests on, and how a size reads (the basis). The grounds are `measured`, the
  master's scale as read or drops on template pages that the scale reproduces, and `lists`, the stencil's own size lists. The
  others are `sample`, a public sample's master page sheets; `plausible`; `rule`, a choice of DiaCraft's own such as 1:1 for the
  drawing aids; and `unknown`;
* **the masters that differ**, by their id within the stencil, compared as a lookup compares: their own scale, and the size the
  sources give them where it is no blank-page size on paper;
* **what is not known**, in words.

The sizes measured on pages, 81 blank-page sizes and 176 drops on the pages of 13 templates, are data of the scale tests
(`unit-tests/crates/engine/src/stencil/model/scale/measured.rs`), which hold the rows to them; those no scale explains are marked
as such.

* A master whose stencil has a row is built at the row's scale, or at its own where the row gives one. Its
  page sheet's `PageScale` and `DrawingScale` hold it: 1:100 is 10 mm to 1,000 mm, and 1:48 a quarter inch to a foot. A drop
  compares that scale with the page's. A master's stencil is the first part of its id (`walls-shell-structure.door`), and a row
  can also hold for an older stencil id. Every other built-in master is built at 1:1.
* The row's **basis** says how a size reads. A **size on paper**, the metric rows' blank-page size, is
  multiplied once, as the master is built, by the scale's denominator: the Door's 9 by 1.5 mm at 1:100 is a master of 900 by 150
  mm. A **size in drawing units**, the US rows' and that of a master sized from its data such as the Elevator, is kept.
  - **The symbols of Welding Symbols and of Geometric Dimensioning and Tolerancing are as large on paper on every page.** They have
    no scale, and their `Width` and `Height` are the size on paper times `ThePage!DrawingScale/ThePage!PageScale`. A handle that
    keeps its distance from the box follows the page in the same way. Within the range of eight a drop writes nothing, and the
    formula follows the page. Beyond it the drop writes the value times the ratio. A resize replaces the formula.
  - Some masters of the two keep their size in drawing units, as those of other stencils do. On every page these are Additional
    arrow, Datum targets and the three callouts. On a metric page they are also Field weld, Surface finish, Statistical tolerance
    and the Text block of Welding Symbols.
  - **Many more symbols, notes and title blocks are as large on paper on every page,** and their metric and US forms are not the same
    list. On both: the north arrows, notes and reference marks of Annotations, the frames of a title block, Maintenance Symbols,
    House of Quality, most of Composite Assemblies, many of Fundamental Items (Classic), and a few masters of other stencils. On a
    metric page also most of Maps and Charts, of Rotating Equipment, of Plumbing and of the classic qualifying symbols; on a US page
    the whole of Analog and Digital Logic. A master with one size for both pages keeps it on paper on both.
  - **Some keep one side on paper.** The height of the Note of the UML stencils and of the title of a Gantt chart, and the distance
    across the two, three and four line buses, are lengths on paper. Their other side stays in drawing units. The Activity box of
    IDEF0, the labels of the space plan and the Note of UML are never lower than their words need at their width.
* The listing (`stencil.list`, `stencil.search`) gives a scaled master's size in drawing units. A drop scales nothing within the
  range of eight, so no length is scaled twice.
* A master with one identity is one master in a drawing, whichever page it lands on first, so it takes the
  row's **metric** scale on every page. A master with two sizes takes the scale of each size's units. A master of the US file
  only, such as the US Track light, gives both its entries the US scale.
* A master with a row in the table of US sizes takes its US scale from that row, whatever its stencil has here:
  Office Equipment is at 1:48 on a US page and at 1:100 on a metric one. For any other master of a stencil whose US scale is not
  known, the US variant is built at the metric ratio, and the row grades it `unknown`.
* A drawing keeps the masters it holds, and a drop of one it holds reuses it. A corrected table reaches
  later drawings and the masters a drawing does not hold, and never changes a saved drawing, its masters, its shapes or its
  units.
* A scale that is not a finite number above 0 reads as 1:1. A size on paper that would give a size in
  drawing units past 1,000,000, or not finite, keeps the family's size at 1:1, so a master's scale and its size always agree.

**For a family**: give each master its size as its specification gives it, a metric size on paper or a US size in drawing units,
and nothing of its scale. A finisher reads the master's size in drawing units for the page's units. A fixed length of a scaled
master's figure, points or rows is a length in drawing units: write a length on paper through the master's scale, or use shares
of the box. Text sizes and line weights stay lengths on paper. A corrected scale, or a master that differs, is a row of the
table. The table's tests hold every measured size to the scale the table gives, by the rule of a drop.

**What the table does not know:**

* The own scale of most masters that are drawn to scale. It was read for the plan symbols, most of which have none, for the
  crime-scene masters and for a few others. The other scales are readings that reproduce the measured drops.
* Most US scales of the stencils drawn to scale.
* The `DropOnPageScale` and the size rows of most shapes after a drop.
* The sizes no scale explains: the US Telephone on the crime-scene page, the Power connection on the control-logic page, and the
  Masonry fence's blank-page height.
* The scale of the metric Hex head and Helical spring. Any scale up to 1:8 reproduces their drops, and the table takes 1:4.

## The Shapes window

The pane follows the reference application's as a tester saw it, with two choices of DiaCraft's own: a tile shows only the
shape, and a tile's tip is the shape's name alone, whether the master has a prompt or not. Colours stay DiaCraft's own.

* **Layout.** The pane starts 3 points from the window's left edge and is 258 points wide (3.2 and 262.4 at 125% scaling), less
  only in a window too narrow for a third of it.
* Its right divider makes it 120 to 560 points wide, which gives one to six columns of 72-point tiles; 96, 174, 252 and 330
  points give one to four. In a window narrower than 1,160 points it is no wider than the larger of a third of the window and
  the window less 600 points.
* From the top: the heading **Shapes** with a **<** that minimises, and the search box with an arrow that does nothing and a
  magnifier. The box is 245 by 26 points, 252 by 25.6 at 125%. Then come **More Shapes**, the stencil titles, a divider and the
  masters of the stencil on view. **During a search the box is followed by the results alone** ([The search box](#the-search-box)).
* **Titles.** Quick Shapes comes first, then a row for each open stencil, 24 points apart. The list starts 120 points tall (96 at
  125%, about 120 pixels at both) and scrolls, and dragging the divider makes it taller.
* The stencil on view is bold in a rounded border. A title cut for room ends in an ellipsis, with the whole title in a tooltip.
  A click shows a stencil, and a click on the one on view changes nothing. A stencil file's title is the one its core properties
  state, else its file's name.
* A row dragged up or down takes the place it is let go at, and `shapes.moveStencil {id, to? | by?}` does the same. The order is the
  window's, and the Quick Shapes stencil and the AutoConnect flyout follow it.
* **Selecting.** A click selects a master and places nothing. Ctrl+click adds or takes out, and Shift+click adds the clicked
  master only.
* A drag shows the shape's outline, dashed, at the size the drop makes it, and a drop places one shape. **A primary drag makes
  its master the only one selected** as it starts, and the keyboard ring moves to it, whether the drag ends in a drop, over the
  pane or with Escape. Ctrl and Shift change nothing there.
* **Ctrl+Enter** (`shapes.insertSelected`) puts the selected masters in the middle of the view, a grid step apart, in one undo
  step. It is one `command.batch`, so more than 256 selected masters are refused. Enter and a double click add nothing.
* A tile's tooltip is the master's name, shown by Options, Advanced, **Show Shapes window ScreenTips** (`window.shapesTips
  {shown?}`). A master's prompt is its accessible description.
* **Keyboard.** F6 goes into the pane and out of it. Tab and Shift+Tab go through the minimise arrow, the search box, More
  Shapes, the title list and the gallery, passing over what is not drawn (during a search, More Shapes and the titles). Under a
  stencil that could not be loaded, **Try Again** and **Close** stand in the place of the tiles and take the keyboard in turn.
  Alt+Space opens the pane's menu, Float Window.
* In the titles, Up and Down move, Enter or Space shows a stencil, and Shift+F10 opens its menu.
* In the gallery the arrows, Home, End, Page Up and Page Down move, and the master moved to is the only one selected. Shift+Enter
  selects or deselects, Ctrl+A selects all, Esc cancels, and no key reaches the page's shapes.
* **A master dropped on the drawing, or a primary drag that started on it, gives the keyboard back to the drawing**, from the
  search box, a tile or another part of the pane. The search box keeps its words and results, and Ctrl+Z, Delete and the
  drawing's other keys act on the drawing with no click.
* A drag that is cancelled, or one that stays over the pane, leaves the keyboard where it was. The search box keeps its words
  and its focus, and a text editor that has the focus keeps it.
* **A title's menu**: Edit Stencil, Save, Save As, Properties, Order (Move Up, Move Down), Reset Stencil, Float Window and Close.
  What DiaCraft lacks is drawn disabled.
* **A master's menu**: Cut, Copy, Paste, Paste Shortcut, Add to My Shapes, Add to or Remove from Quick Shapes, the item that
  makes a master, Delete Master, Rename Master, Edit Master and Help. Copy, Add to My Shapes ([in the window](#my-shapes-in-the-window)),
  the Quick Shapes item, Help (`window.masterHelp`) and, on a stencil that can change,
  [the rows that change it](#changing-the-masters-of-a-stencil) work. Paste Shortcut is drawn disabled.
* **More Shapes**: My Shapes ([in the window](#my-shapes-in-the-window)), then the categories of the built-in stencils in alphabetical order, the drawing aids'
  category last. Each category is a submenu of its folders in alphabetical order, then its stencils, the open ones first with a
  check mark. A folder opens a submenu of its own.
* Below the categories come Open Stencil, the two items that make a stencil (Metric and US Units) and **Show Document Stencil**
  (`window.documentStencil`), ticked while the drawing shows it.
* **A stencil's row opens the stencil and shows it, or closes it when it is checked, and the menu and its open submenus stay
  open.** While they stay open the rows keep their places, the check marks change at once, and the open stencils come first the
  next time it opens.
* A click outside the menu or Escape closes it. So do Open Stencil and a title row of the minimised strip's menu.
* **A category's row, and a folder's at every depth, carries a dot while any stencil under it is open**, where the reference
  marks only the stencils. A stencil in two folders marks both paths.
* With the keys: Enter on More Shapes opens the menu, Up and Down move between its rows, Right opens a category or folder and
  goes into it, and Left goes back. Enter or Space on a stencil's row opens or closes it and leaves the keyboard on the row, and
  Escape closes. The row with the keyboard has a ring.
* **Close** on a title's menu (`shapes.closeStencil {id}`, `stencil.close`) takes a stencil file or a built-in stencil out of the
  list, and More Shapes opens a built-in one again. A saved drawing records the built-in stencils open at the time.
* **Minimise.** The **<** leaves a strip 55 points wide (53.6 at 125%) with the arrow that expands, the More Shapes icon and one
  column of the masters of the stencil on view. Behind the icon are the open stencils and More Shapes, folders and all. The
  strip's masters select, drag and have their menus as in the gallery, and expanding gives the pane back its width. **During a
  search** the column lists the results ([The search box](#the-search-box)).
* **Dock and float.** The heading is dragged as the title of a pane: the window docks at the left, the right, the top or the bottom of
  the drawing, and floats elsewhere at its docked size. A right click on the heading, or Alt+Space, opens its menu, with Float Window,
  AutoHide and the four sides. The rules are on [the window page](window.md#the-docks).
* **Window state.** `window_state` has `shapesFloating`, `shapesDock`, `shapesSelection` (master ids in the order chosen), `shapesFocus`,
  `stencilOrder` (the stencil ids as listed) and `shapesTips`. `shapesFocus` is `collapse`, `expand`, `search`, `more`,
  `title:<id>`, `tile:<id>`, `moreResults:<stencil id>`, `openStencil:<stencil id>`, `expandShapes:<stencil id>` or null.
* **Not built**: the five master views, the search arrow's list and the icon editor.

### Changing the masters of a stencil

The rows that change a stencil are live on a stencil open for editing and on the Document Stencil. On every other stencil they
are grayed, and the tip is the engine's words for why. A list that gathers masters of several stencils (Quick Shapes, search results) grays
them too: the stencil's own list changes it.

* **The rows.** **Cut** (`master.cut`), **Paste** (`master.paste`, at the end, with the pasted masters selected), `New Master...`,
  **Delete Master**, **Rename Master**, and **Edit Master ›** with **Edit Master Shape** (`master.edit`), **Master Properties...**
  ([`window.masterProperties`](window.md)) and **Edit Icon Image...** (`window.iconEditor`). A choice acts on the selected
  masters, or on the one under the pointer when it is not selected, and a right click selects that one alone. The empty part of the tiles has
  **Paste** and `New Master...`.
* **Delete.** A master that no shape uses goes at once. Where shapes use it, the window asks first, with OK the default, and OK deletes it
  and keeps the shapes as plain shapes, in one step. The **Delete** key and **Backspace** name the step **Delete**, and the menu **Delete Master**.
* **Rename.** F2 or the menu opens a box over the lower edge of the tile, as wide as the tile and at least 120 points, with the name
  selected. Enter and a press elsewhere keep the name; Escape and an empty name drop it. A taken name shows with the number it got.
* **Keys.** Delete and Backspace delete, Ctrl+X cuts, Ctrl+V pastes and F2 renames (on a Mac with Command). Ctrl+Z and Ctrl+Y do nothing
  while the gallery has the keyboard: a press on the page undoes the stencil's steps.
### My Shapes in the window

**More Shapes, My Shapes.** A submenu lists the files of `stencil.my_shapes`, by name and then Favorites. An open one is
ticked. A click opens a file (`stencil.open {my_shapes}`) and shows it, or closes an open one (`shapes.closeStencil`), and the menus
stay open. A stencil with changes asks first, as Close on its title does. An empty folder shows the greyed row `No stencils yet`.
Past 256 files a last greyed row counts the others. Where the folder cannot be listed the row is greyed with the reason.

**Add to My Shapes on a master's menu.** The same files without ticks, then Favorites where no file is called so, and
`Add to New Stencil...`. The row acts on the selected masters, or on the one under the pointer when that is not selected, with
`master.add_to_my_shapes` (one call for each stencil the masters stand in). It is greyed with no drawing open. The status bar says what
was added. `Add to New Stencil...` asks for a name, offering the first free of Stencil1, Stencil2 and so on; a refusal is said in the card,
which stays.

The list is read when a menu that holds one of the two rows is drawn, and again after a command that writes to My Shapes or opens or
closes a stencil.

### Drags onto and within a stencil

What a drag lets go on the Shapes window (-3 and -6).

* **Shapes of the page** moved over the tiles of a stencil open for editing leave no ghost on the page. A bar shows the place, and the
  pointer is the Move pointer, or the Copy pointer while Ctrl is held. Letting go sends `master.from_shapes {stencil, page, shapes,
  at, take}`, with `take` false while Ctrl is held. Escape calls the drag off.
* **A tile** that rests 600 ms on the title of a stencil open for editing opens that stencil, and the drag goes on. Let go on such a
  title, or on the tiles of another stencil, it sends `master.copy_to`. On a title the copy goes to the end.
* **Within a stencil open for editing** a tile moves by `master.move`. Above the divider it becomes a Quick Shape, as in every
  stencil.
* **A stencil that is not open for editing** shows the no-drop pointer, and letting go gives the engine's words. Its Quick Shapes work
  as in the other stencils.
* What landed is the selection of the tiles, and the keyboard stays where it was. With a word in the search box the drop goes to the
  end. A drag that rests within 24 points of the top or the bottom of the tiles scrolls them.
* A finger drags tiles by the same rules, and drags no shape of the page into the pane. A Shapes window outside the program's window
  takes tiles only.

### Copy of a master

A master menu's **Copy** and **Ctrl+C** in the gallery run `shapes.copy`, which runs `stencil.copy {masters: [{master, stencil?}],
page?}`.

The session's clipboard takes **what a drop of each master would make**, so `edit.paste` places it.

* The drops are made aside, on an empty copy of the page's cells with the drawing's masters, styles, themes, colours and faces.
  The first lands at the middle of the page, and each later one a paste's step right and down.
* The copy counts as one from another drawing, so a paste brings the master and what it uses,
  and the first paste lands where the drops were.
* The drawing, its history and its revision are not changed. No picture of the shapes goes to the system clipboard.
* It is refused, with the clipboard as it was, for no master or more than 256, an unknown one, and a drop the engine refuses. So
  are a master that places no shape on an empty page, such as a report master that matches nothing, and shapes the shapes
  format cannot hold.

The menu's Copy takes every selected master when the tile right-clicked is one of them, else that master
alone, and the selection stays. Ctrl+C takes the selected masters.

## Search for shapes

`stencil.search` finds masters in every stencil by the whole words of their names and search words. When no shape matches as
typed, it allows one small typo.

**What matches.** A *word* is a run of letters and digits, and everything else parts words, so `Pump-House` is two.

* A master matches a query word when the word is **a whole word, in any case,** of the master's name or of its search words.
  `Air Cond` finds no `Air Conditioner`, and `air` does. The same word twice is one word.
* `İ`, `I`, `ı` and `i` are one letter here, as a stencil says no language: `işlem` finds `İşlem`, and `ısı` finds `ISI`. The
  answer's `words` have an `i` for each. Every other accent counts.
* With **AND** (`mode: "all"`, the default) a master needs every word of the query, and with **OR** (`"any"`) one of them. The
  window command `shapes.search {mode}` chooses, and the choice is not saved.
* **A stencil's name is not searched.** A shape is found only by its own name and search words. A built-in shape's search words
  include its stencil's subject words.

**One small typo.** It is read only when a search finds **no** shape. A typed word of five
letters or more then also counts for a word one letter away: one letter added, left out or changed, or two neighbours
swapped.

* The first letter stays, and the whole word is compared: `dimond` finds Diamond, and `rectang` finds no Rectangle.
* A word of under five letters, with a digit, or with Han, Hiragana or Katakana letters counts only as typed. A Hangul
  syllable is one letter.
* AND and OR work as ever, a near word counting as found. Subject words are read, and a stencil's name is still not.
* The answer has the groups, the order and the 500 places of any other, and says `near: true`. Every other answer has no
  `near` key and lists no near shape.
* One reading of a master decides both, so nothing more is charged.

**Search words.** A stencil file's master has its name (`Name`, else `NameU`) and the text of its
`ShapeKeywords` cell. The cell is read on the master's page sheet and on the sheets of its first eight shapes, as a `V` or as the
element's text.

* A built-in master's words are a table by id: plain English words for what the figure is called elsewhere or used for. A
  diamond is also a rhombus, and a decision a branch. They are written from the figures and general knowledge, copied from no
  stencil, and not written into a drawing.
* A built-in master whose stencil spec gives it search words is found by each of them. A word that other masters have as well
  is not left out: a search then lists them all.
* A hidden master is not found.

**A stencil's subject words.** Every stencil DiaCraft ships has a few **subject words**: the words a person
types for the kind of shape it holds. Examples are `plumbing`; `breaker`, `box` and `panel` for Residential Equipment; and
`valve` for each stencil of valves.

* A search reads them as search words of each of the stencil's shapes. So `plumbing` lists the 22 shapes of Plumbing, though
  none has the word in its name, and `plumbing boiler` lists its Boiler.
* One table holds them, a line for each of the 276 stencils: the 270 made in code and the six bundled files, which have their
  words whether open or closed.
* A shape that two stencils list has under each that stencil's words. **A stencil file a person opens has none**, whatever it is
  named.
* Only the search reads them: no drawing and no stencil file is written with them. They count toward the bytes with
  the shape's other words, at most 100 a shape.

**Which stencils.** Every **built-in stencil, open or not**, every **bundled stencil, open or not**, and every
**open stencil file**. A template that left the flowchart closed does not hide it, and the answer says `open`.

* They are read in this order, which decides what is read when the budget runs out: the open built-in stencils in the
  window's order, then the others in the catalogue's, then the closed bundled stencils, then the open files.
* A built-in master's name and search words are in the stencil index. So a shape of a closed stencil is found without reading a
  file; in the browser, also before its file is fetched, once the list of shapes is here.
* In the window its tile shows at once as a plain box, the shape's name in its tooltip, and the file is fetched as the tile
  comes into view.
* The Online group and Download are not built.

**Closed bundled stencils.** The six bundled files are searched while closed too, so `flower` lists the Flowers
shapes before the stencil is opened.

* The stencil index holds a row for each of their 261 masters: the master's `ID`, name, size, connection points, tile picture
  and `ShapeKeywords` words, which is what opening the file lists. So the search reads and fetches no file.
* A closed one's group is a stencil file's, `builtin: false` with `open: false`, and its masters are named by `stencil` and `id`
  as an open file's are.
* **A command that takes such a master reads the file and does not open the stencil.** That holds for `shape.drop`,
  `shape.change`, `connector.autoconnect`, `stencil.copy`, `stencil.icon`, `stencil.add_quick`, `stencil.remove_quick` and the
  window's `window.masterHelp`.
* The session keeps the read beside the open stencils, in no list and no drawing's list, so the file is read once.
  `stencil.open` takes that read, and starting another drawing lets it go.
* In the browser the file is fetched first. The command answers `not_loaded` and runs again when the file has come, and a
  search result's tile is a box with the name until then.
* **In the window a tile of such a shape is a box until its file has been read**, beside the window's thread: two files at a time
  at most, those of the tiles in view. Another search leaves none waiting. The window's session keeps what was read, so the next
  search reads nothing.

**The order of the answer.** **One group for each stencil** that holds a match, whatever found its shapes.

* **The groups of the open stencils come first, then those of the closed ones, each run in the order of the stencils' names.
  The masters of a group go in the order of theirs.**
* Names are compared in lower case, character by character, by Unicode code point. A space and punctuation come before digits,
  digits before letters, and a name that begins another before it: `Bath` before `Bath(side)`, `Gadget 10` before `Gadget 2`.
* Of two open stencils of one name, a stencil DiaCraft ships comes first, then the stencil files in the order they were opened.
  Two masters of one name keep the stencil's order. A stencil's place in the title list changes nothing.
* An answer of near matches goes in the same order.

**The budget.** A query is refused in words past 256 characters, 16 different words or a word of 64 characters.
Dropping a word from an AND would find more, not fewer.

* The search looks at **at most 100,000 masters and reads at most 16 MiB of names and search words**. Each master is charged for
  its text before it is read, a search word text is read to 4,096 bytes and no further, and a master stops being read once it is
  decided.
* **A search that meets either limit stops and says so**: `complete` is false, `searched` and `total` say how far it got, and a
  note in words names the limit. A limit reached never lets more through.
* A search that a limit stops before it finds a shape as typed lists the near ones it has read, and says that it stopped.
* At most **500** masters are listed (`listed`, `truncated`). **First come those that matched by their own name and search
  words**, the names an alias keeps among them. **Then, as far as places are left, come those that needed their stencil's subject
  words.**
* Each kind is taken in the order, and the list stands in that order. `matches` counts them all.
* **A list that is full says what it left out.** `stencils_left_out` counts the stencils that hold a match and have no group. A
  note says how many match and how many are listed. It then names at most three of those stencils, in the order of the groups:
  "6 stencils with matches are not listed: Name, Name, Name and 3 more."

### The search box

The box at the top has the prompt **Search shapes** and a magnifier at its right.

* **Typing narrows the masters of the stencil on view by name.** **Enter or the magnifier searches every stencil**, through the
  window command `shapes.search {text, mode?}`. No `text` searches the words of the last search again, and blank text clears
  the search.
* **While a search is on, the results are the view**, the stencil `search`, with no title row and no Close. They take the place
  of More Shapes, the title list, its divider and the open stencil's tiles; the box stays. The minimised strip keeps the More Shapes
  icon.
* Each stencil's matches stand under its name, the open stencils first and each run in the order of the names,
  whatever order the titles are in.
* **A heading shows its first four masters.** One that holds more has **More results...** under them, which shows all of them:
  the window command `shapes.moreResults {stencil}`, element `shapes.moreResults.<stencil id>`. It takes the keyboard in the Tab
  order after the tiles, and Enter or Space presses it. A search, or a change of mode, starts every heading at four again.
* **The minimised strip lists the results** under a small button for each heading, named **Expand shapes: *heading***, element
  `shapes.expandShapes.<stencil id>`. A press opens the pane with that heading at the top, and a press from the keyboard goes on to
  its first shape. Under each button come the shapes its heading shows, which are dragged as from any strip. A heading has no More
  results here. The buttons take the keyboard in the Tab order after the tiles. When nothing is found the results say **No
  matches**, and the strip is empty under its icon.
* **While a search is on, the magnifier is Stop search**, a cross; the element keeps the name `shapes.search.button`. It takes
  the results away, empties the box, brings the title list back as it was and shows the stencil shown before. The box has no
  clear cross of its own.
* The box keeps the words. Taking them out resets the search and shows the stencil shown before it.
* Putting another stencil on view, by `window.stencil` or by the strip's More Shapes opening one, ends the search and shows it. A refused
  query is told in the status bar, and the results stay as they were.
* In the browser, a search made before the list of shapes has come shows what it found with **Searching the other
  stencils…** under it, element `shapes.searching`, and is made again by itself when the list is here. If the list cannot be had,
  the reason stands there with **Try Again**.
* `window_state` has `shapeSearch` (`text`, `mode`, `matches`, `listed`, `complete`).
* The search writes nothing.
* **Not built**: the Online group and Download, the Options page for the AND or OR choice and the option that hides the box, and
  what the box's drop-down arrow opens.

## Quick Shapes

`stencil.quick`, `stencil.add_quick`, `stencil.remove_quick` and `stencil.reset` read and change the Quick Shapes of each stencil:
the masters above its divider, which feed the AutoConnect flyout.

Quick Shapes are the masters above the thin divider in a stencil, typically two to six. A master is added by dragging
it across the divider or with Add to Quick Shapes, and taken away the same way.

* A stencil called Quick Shapes gathers those of every open stencil, each stencil's group under its name when there are several.
* **The AutoConnect strip shows at most four**, the first four of the stencil that is selected.
* Reset Stencil gives the stencil its own back.

**The group of a stencil.** **A built-in stencil with nothing set has its first four masters that are neither connectors
nor hidden**, unless its family names its own default. That is the masters the family names, in its order, connectors
among them, or an empty list for none. **A stencil file with nothing set has none**, and shows an empty group with its hint.

* **The group is the drawing's**, as the AutoConnect box is. It is kept in DiaCraft's own extension data, so **every format
  carries it**: `.diacraft`, VSDX and `.odg`. A VSDX stencil file does not, and no stencil file is written to by a choice.
* The data is a child `quick_shapes` whose attribute `v` is JSON: `[["b", "basic", ["rectangle", ...]], ["f",
  "Mine/0c1d2e3f4a5b6c7d", ["5", ...]]]`. A built-in stencil goes by its id, a stencil file by the file's name and a hash of its
  path, and a master by its id.
* A drawing whose groups are all the stencils' own holds none of it.
* **A change is no undo step and makes the drawing unsaved**, as a setting does. Undo and redo carry it across.
* **A save that gives a stencil another file takes its group along**: the first save of a stencil with no file, and Save As
  under another name. The group of the saved stencil wins over one the drawing holds for that file, and the drawing keeps none
  for the file saved from, unless another open stencil goes by the same key. A save that fails changes nothing.
* The group keeps the order the masters were added in. A master added again moves to the place asked, `at`, from 0.
* The masters below the divider keep the stencil's own order.
* A group may be **empty** when the drawing set it so; the strip then offers the stencil's first four masters, so no stencil is
  one the arrows cannot use.
* **The strip offers the first four masters of the group that it may offer**, fewer when there are fewer.
  It is not filled from the rest.
* **Caps.** A group names at most **24** masters, a drawing holds the groups of at most **32** stencils, a key is at most 128
  bytes and the data at most 64 KiB.
* Data past the caps, or that is not what this build writes, is **unreadable**. The stencils' own groups are shown, `readable` is
  false, the data is **kept as it is**, and a change is refused in words.
* An entry for a stencil that is not open stays in the data. One for a master that is gone is passed over when the group is
  read.
* Two stencil files of one name in two folders, or a renamed copy, have groups of their own. The drawing holds a hash of the
  path and no text of it.
* The browser's files in memory have no lasting path, and are kept by name. A group the drawing holds by a file's name alone,
  as the browser writes it, is read for a file of that name that has none of its own. So a group set in the browser shows on the
  desktop for the same stencil file.
* Reset Stencil on such a file gives it an empty group and leaves the others theirs.
* **What is written always reads back the same.** A file's name with a control character, or past 128 bytes, is kept with each
  control character as U+FFFD and cut at a character boundary at 128 bytes. So two names that differ only past the cut, or only
  in their control characters, share a group.
* A key the data cannot hold at all, a file with no name, is refused in words. So is a change whose data would not read back as
  it is held, past 64 KiB: the text is read back before it is written, and nothing is written.
* A stencil file that is not open when the drawing is reopened keeps its entry.

**What feeds the strip.** **A master feeds the strip** when it is no connector and **no part of a
structure**, and its stencil feeds the strip. **Every built-in stencil but Arrow Shapes, and every stencil file**, feed it.

* A part of a structure is a Swimlane or a Separator, whose drop goes in a list of lanes or phases. So is a stencil file's master
  whose shape is typed `Container` or `List`, and a built-in master of the container role, a package or a subject.
* **A built-in master that no connector joins feeds nothing either**, as the C4 Model's title and key, which have no connection
  point. The strip adds a shape and joins it to the one it came from.
* Such masters stay Quick Shapes where they are, for the group is the person's choice and the Quick Shapes stencil gathers them.
  The strip passes over them.
* **A stencil that feeds the strip nothing**, such as Arrow Shapes, the Cross-Functional Flowchart Shapes or a file of parts,
  gives it what the first open stencil that feeds it offers, in the window's order. `stencil.quick`'s `offer.stencil` says which.
* With no open stencil that feeds it, the arrows still show and a click on one still joins or copies, and no flyout opens.
* `stencil.list` marks a part `part: true` and `autoconnect: false`, and a master of Arrow Shapes `autoconnect: false`. A built-in
  master of a container has `autoconnect: false` and no `part`, for its drop is a shape of its outline.
* **A part that reaches the strip from a file**, a stencil file's container or list master or a group that names one, is passed
  over by the flyout and by the Quick Shapes stencil's strip.
* **Let go on an AutoConnect arrow, such a part is dropped as a drop of it is**, and joined to nothing. A Swimlane on a page with
  lanes is inserted in the list, and on a page with none it is the shape it is drawn as.
* **`connector.autoconnect` naming one is refused in words**, with nothing changed: "a part of a structure ... drop it with
  shape.drop".

**`stencil.quick`** needs no drawing. Without `stencil`, or as `quick`, it is **the Quick Shapes stencil**: the group of every
open stencil in the window's order, and `offer` the first four among them the strip may offer. With a stencil's id it is that
stencil's group and the strip it offers. A master of a stencil file carries `stencil`, the id a drop takes.

**`stencil.add_quick`, `stencil.remove_quick` and `stencil.reset`** answer the group and `changed`. A call that changes nothing is
no edit. The first change of a stencil that had nothing set copies its default group in, so a change is a change of what is
shown. A stencil that is not there, a master not in it and an `at` that is not a whole number are refused in words.

**In the window**, a stencil's gallery is its Quick Shapes above a thin divider and the rest below it. A group the drawing emptied
shows the hint **Drop Quick Shapes here**.

* **The Quick Shapes stencil** (`window.stencil quick`) has the groups of the open stencils under their names, in the order of
  the title list.
* **Right-click on a tile** offers **Add to Quick Shapes** or **Remove from Quick Shapes**. **Reset Stencil** is on the stencil
  title's menu.
* **A tile dragged and let go inside the window** changes its group, and is not dropped on the page. Above the divider it becomes
  a Quick Shape at the tile it was let go on; below it, it is one no more.
* The flyout of the AutoConnect arrows offers the strip of the stencil on view, the same as `stencil.quick`'s `offer`. A
  gathering shows the first four it may offer. Where the stencil on view feeds the strip nothing, the flyout offers that of the
  first stencil of the window's list that feeds it.

## The catalogue at thousands of masters

The built-in catalogue holds thousands of masters. What a listing, a search, a lookup and the Shapes window cost is held by
counts on a synthetic catalogue of 6,072 masters, built only for tests.

* A master's description is static data. `stencil.list`, `stencil.search` and `stencil.quick` read
  descriptions and **make no master and no geometry**. A master is made when it is dropped, or drawn as a tile or a ghost on a
  scratch drawing or a copy.
* A listing or a search reads each listed description once. A master that two stencils list is listed, searched and
  counted under each, and is one master.
* **No listing or search looks a master up by its id.** The listings of the stencils that name their members are resolved once
  for the catalogue, by one walk in its order that stops at the last master they name. A master with a US and a metric size
  gives both (`variants`) and is sized from them.
* A lookup of a master by id or name reads one description from an index made once, by the first lookup.
  That serves `shape.drop`, `shape.change`, `connector.autoconnect` and the window. The index takes about 134 bytes a master.
* It holds at most 65,536 masters; a larger catalogue is walked, with the same answer. A name two masters share is the first
  one's in the catalogue's order. A lookup within one named stencil walks that stencil.
* The index holds nothing of a stencil file: an opened file keeps its own, which goes when the file is closed.
* The Shapes window keeps at most **1,024 figures**, masters' outlines read for tiles, in **128 MiB** of
  points and triangles. It keeps at most **512 icon textures**, drawn masters among them, in **64 MiB** of pixels, giving up those
  looked at longest ago.
* The caps hold a view of the largest figures and icons, a figure being at most 20,000 points and an icon 256 pixels a side, so
  what is on view is not read again for each frame.
* A figure is read when its tile first comes into view. A stencil file that is closed gives up its figures and icons.
* **Unchanged by the size**: the search's rules and budgets, the order and fields of every answer, the window's 2,048 masters of
  a stencil and the 500 listed matches of a search. The window holds up to 1,024 stencils, and a built-in stencil's entry gives
  `category_path`.
* **Opening More Shapes** builds the menu, its categories and its folders from the stencils the window holds. It reads no
  description, makes no entry, looks no master up and makes no master. Choosing a closed family lists the open stencils again.

## Control handles

A shape's **control handles** are the rows of its `Control` section; a formula spells the section `Controls`. Each is a point a
person drags to reshape the shape, whose `X` and `Y` other formulas read. A yellow handle runs a shape's own change, and hovering
it shows what it does. `shape.controls` lists them and `shape.move_control` drags one ([the draw page](draw.md) gives their
answers). **Every shape is dragged by the one path**: the window's gesture sends `shape.move_control`, and a stencil family that
wants more from a handle gives its master a construction the same command calls.

* `shape.controls` lists the shape's own `Control` rows in the section's order, `index` from 0. Its `row` is the name a formula
  spells (`Length`, `Row_1`); `x` and `y` are the place on the page in inches, and `local_x` and `local_y` in the shape's frame.
* It gives the two behaviours as the cells hold them, null for a value that is no whole number. It also gives `visible`, the
  axes the handle moves on, `CanGlue` and the tip (`Prompt`).
* `shown` is false when `NoCtlHandles` is 1. A member's rows are its own, and a group's listing has none of its members'. At most
  1,024 rows are read, and a shape with more is refused in words.
* `shape.move_control` takes `row` as a name in any letter case or a place from 0, and the place to go to as `x` and `y` or as
  `dx` and `dy`. It is one undo step, none when nothing moved.
* Its answer's `guarded` lists the cells a `GUARD` kept (`X`, `Y`), and `law` names the master whose own construction answered
  the drag, else null.
* It refuses in words, changing nothing: a hidden handle, a shape whose `NoCtlHandles` is 1, a row the shape lacks, a place past
  1,000,000 inches, and a shape on a locked layer.
* Both are **enabled** with a document open, as every editing command is. The window never asks a question: a refusal is a line
  in the status bar.

**The tips.** Every handle of a built-in master holds a tip in its row's `Prompt`, which says what the handle does ("Move the label",
"Turn the stem"). The words are DiaCraft's own. They belong to the drawing, so they are English in every language, as the names
of masters are. A handle of which no more is known says "Change the shape". A drawing that holds a master of an earlier
DiaCraft keeps that master's handles as they are.

**The UML interfaces.** The `Row_1` handle of a Provided and a Required Interface says which way the head lies. The stem, its foot
and the ball or socket turn about the middle of the bottom edge toward the handle. While the handle is on that point, as on a
drop, the figure stands upright. A connector glued to the whole interface meets its box while the figure is upright, and the
drawn figure once it turns. The label keeps its own handle.

**A name strip is never taller than its shape.** The strip that holds the name of a Subsystem or a State is as tall as the shape
where the shape is lower than the strip, so the name stays inside the shape.

**The handles.** The rows are read after inheritance, once for each revision. `X` and `Y` are carried to the page
through the shape's pose and the poses of the groups it is in, turns and flips included. They are divided by the page's drawing
units to a paper inch, so a page drawn at 1:2 has the handle at half the drawing's place.

`X Behavior` and `Y Behavior` (`XCon`, `YCon`) read:

* 0 proportional, and 1 proportional and held, where the handle does not move on that axis;
* 2 a distance from the left or bottom edge, 3 from the middle, and 4 from the right or top edge;
* 5 to 9 the same with the handle hidden, which either cell can hide.

Any other value, such as the 11 some files hold, is kept and read as 0.

No handle is offered for a hidden row, for a shape whose `NoCtlHandles` is 1, or for a row whose place is not
a number within 1,000,000 inches; a file may hold `1E295`. `CanGlue` and `Prompt` are read and told, and the window shows the tip
on hover.

The handle goes to the place asked, carried into the shape's frame and **held on each axis its behaviour holds**.

* An axis that moves is written so that its behaviour holds through a resize. That is a share of `Width` or `Height` for 0
  (`Width*0.25`), and `Width*0.5` plus the distance from the middle for 3 (`Width*0.5+0.5 in`).
* For 4 it is `Width` less the distance from the edge (`Width-0.5 in`). For 2, and for a share of a size of 0 such as a line's
  height, it is a length. Numbers keep every digit.
* A `BOUND` or `SETATREF` formula is kept and takes the number.
* A place that the `.odg` reader wrote as a value of a path that stretches (`Width*k/User.ODFViewWidth`) is written in that
  form again, so that a resize keeps the value the handle drives.
* **A cell `GUARD` protects stays where it is**, for a drag is a drawing write. The other axis still moves, and the answer names
  the cell kept.
* The drag is not snapped. What the shape's other formulas then do is the shape's own: the page is worked out again, as after
  any cell write.

**A master's own construction.** A stencil family gives a built-in master a drag of its own in one place.

* Given the page, the shape, the row's name and the distance asked in the shape's frame, not held to the row's axes, it answers
  one `sheet.set_cells` request. The drag makes it in its place, by the ShapeSheet's write rules, in the same undo step.
* With no such answer, the row is left. A member of a group, a master that is not built in and a row the
  construction does not name go the generic way.
* **Silt Chain's Length** is one. It adds the local x to `X` and changes the guarded `Height` by the signed length of the drag,
  which raises the outer height that an ordinary resize keeps.
* **The height of the second line of a baseline** (its fifth handle) is one. It writes `User.LineStep`, the distance of the lines,
  and the handle keeps its formula, so that it still goes with the first line.
* **The yellow handle of a BPMN Text Annotation** ties the note to the shape it is let go on, or puts the end of its leader at the
  place.
* **Reposition Wall** of an "L" and a "T" Room is another: it moves one wall of the room ([Doors, windows and wall
  fixtures](shapes.md#doors-windows-and-wall-fixtures)).

**An evidence marker's measuring line.** A marker of the Evidence stencil draws a line from its middle to its handle
Connect to Reference Point. Its Shape Data hold the straight distance to that end and the angle: the bearing from the end to the marker,
clockwise from upright, 0 to 360 degrees. The rows Horizontal Position and Vertical Position read 0.

* On a drop the handle stands at the origin of the page, (0, 0). Its two formulas read where the marker stands, so the line ends
  there after a move, in a group and on another page.
* A drag takes the handle off the origin, and it is then held in parts of the marker's size: it moves with the marker.
* Let go on a Reference point, the handle holds to that point's pin, so the line and the data follow the point.
* Hide Reference Line hides the line and keeps the data. A turned or flipped marker measures as if it were upright.

A shape on a locked layer is refused. No `Protection` lock names a control
handle, and the ordinary resize locks do not stop one.

**In the window**, the one shape selected with the Pointer Tool shows a yellow diamond at each handle it offers, at most 256. It
may be a top-level shape, a group, or a member chosen by a second click. The theme token is `control_handle`, and each handle is
the element `shape.control.<n>`, `n` the row's place from 0.

* The pointer over a handle shows the crosshair and the row's tip.
* A press within reach takes the nearest handle when it is as near as the shape's nearest sizing handle or nearer, for it is
  drawn over them.
* The callout's yellow handle and the rotation handle keep their presses. A connector's leg handle keeps its press from a
  control handle on it, and over a connector's end the control handle is taken before the end.
* A locked shape has no rotation handle, so a control handle at its place is offered.
* The drag draws the handle where it would go, held to its axes, with a dashed line from where it was. **The release sends one
  `shape.move_control` with the pointer's travel** (`dx`, `dy`).
* A press with no drag, and a drag back to where it began, send nothing, and Escape drops it. The window state's `controls`
  gives the handles and the drag ([the control protocol](../control-protocol.md)).

**For a stencil family**: give the master's `Control` rows their behaviours and tips, and the window offers them with no code of
the family's. Where the handle must do more than move its row, give the master a construction and test it through
`shape.move_control`. Apply only measured effects: an unchanged sample, a whole-shape motion and a row with no distinct marker
establish none.

**Measured and designed.** The commands are tested against measured effects: Silt Chain's height, its first handle's x and its
first member's width, and Pebble Sill's positive first handle x from 1.0 mm. Everything else here is DiaCraft's design: the
axes held, the formulas written, a guard kept, a hidden handle refused and the four frames' thickness handles.

**Not built.**

* A dragged handle is not glued to another shape, but for a network backbone's arm, an evidence marker's line and a BPMN Text
  Annotation's: `CanGlue` is read and kept.
  `CtrlAsInput` is not read.
* A row whose place a file holds as a value, and that was never dragged, is not moved by a resize of its shape.
* The drag previews the handle and not the reshaped outline: no preview reads `UpdateAlignBox`, `XDyn` or `YDyn`.
* A hidden handle is offered for a drag by no other way.

## Custom fill and line patterns

A `FillPattern` or a `LinePattern` of 254 whose formula is `USE("<name>")` paints a **pattern master**. That is a master of the
drawing found by its `NameU` or `UniqueID`, as a custom line end's is. The stencils of patterns, such as the Extras' Custom
Patterns and Custom Line Patterns and the garden tiles, declare their masters.

So do the 19 PID masters of Instruments, which hold the marks of its 19 signal lines. A drop of a signal line brings its PID
master into the drawing once, and the line's `LinePattern` is 254 with `USE("PID ...")` of that master, or `USE` of its
`UniqueID` when the drawing has another master of the name.

A name is found **whatever the letter case**, in every language. A master that has it letter for letter comes first. Else the first
master whose `NameU` is it in any case is meant, and else the first whose `UniqueID` is, white space round it left out. So it is
for patterns, line ends and custom color sets.

`shape.format` takes `fill_pattern_master`, `line_pattern_master`, `begin_arrow_master` and `end_arrow_master`, each the id or the
name of a master of that kind. `FillPattern`, `LinePattern`, `BeginArrow` or `EndArrow` becomes `USE("<NameU>")` with the value
254, in the same undo step as the rest. `document.next_format` takes the same keys for the next shape drawn.

`pattern_stencil` says where these masters are:

| `pattern_stencil` | The masters |
| --- | --- |
| left out | DiaCraft's built-in masters. There are none for the line ends, which `begin_marker` and `end_marker` name |
| `document` | The drawing's own patterns ([below](#the-patterns-of-a-drawing)) |
| the id of an open stencil file | The masters of that file, by their `PatternFlags` |

A built-in master, and one of a stencil file, is copied into the drawing once. In a master window `document` is refused, for the
drawing's masters are not in the window's document.

* A family declares a pattern master as a fill (a tiling and whether it scales) or a line (a mode and
  whether it scales). The build writes the master's `PatternFlags` by the bits.
* A fill is 4, with `&H1000` for one centred copy, `&H2000` for one stretched copy, and `&H4000` to scale with the page.
* A line is 1, with 16 for copies placed and turned, 32 for one copy over the whole line, 48 for copies on top of the line,
  and 64 to scale with the page. No bit is a tile repeated, or copies bent to the line.
* Every other master keeps its flags: 2 for a hidden line end, else 0.
* `stencil.list` and `stencil.search` give `pattern: "fill"` or `"line"` for such a master, so the window lists it without
  building it. The tile of a fill or a line is the box of the master's shapes.
* The renderer reads every value by its bits. 4 is a fill pattern repeated, 4100 one copy centred, 16388
  repeated and scaled, 20484 centred and scaled, and 8196 stretched. Both `&H1000` and `&H2000` is centred.
* 1 is a line of bent copies, 17 of copies placed and turned, 33 of one copy and 49 of copies on top of the line. 65, 81, 97 and
  113 are the same scaled. A master whose flags lack the bit is no pattern of that kind.
* The tile of a fill whose master has **one top shape**, a shape or a group, is the box of that shape, by its
  `Width` and `Height`. The shape is laid in its own frame: its own `Angle`, `FlipX` and `FlipY` do not count, nor does its place
  on the page, and what stands inside a group keeps its place, turn and flips there. The size of the page says nothing then: one
  circle of a quarter inch on a letter page repeats every quarter inch.
  - With **two or more** top shapes the tile is **the master's page**, `PageWidth` by `PageHeight` from its lower-left corner. So the
    loose lines of a hatch meet the ones of the next copy. A page with no size, or with a side of 0, gives the box round all of them.
  - Two shapes in the middle of a letter page show nothing in a small shape. Grouped, they repeat by the box of the group.
  - One centred copy has the middle of the tile on the middle of the fill, and a stretched one has the tile over the whole fill.
    A level or an upright line alone stands in the middle of the fill when it is centred.
  - With two or more, every shape is in the tile as the master places, turns and flips it. What leaves the tile is drawn too.
  - A shape with no line and no fill counts. Such a rectangle in one group with the others leaves space between the copies.
  - A guide counts as a top shape too, though it is not drawn. So one shape and a guide repeat by the page.
  - A side of no length is 1 inch on paper in a tile that repeats. A level line alone stands at the lower edge of its tile, and an
    upright one at the left edge.
* A tile is as big on paper as the master's page is under its own `PageScale` over `DrawingScale`. One that **scales with the
  page** (`&H4000`) takes a unit of the master as a unit of the drawing, which the page's scale sizes.
* The tile's shapes are drawn **with their own formats**. A section that fills paints its shape's foreground,
  a gradient its first stop and a hatch its marks, and an outline is stroked solid in its line colour at its weight.
* **The shape that wears the pattern gives two colours.** Black (0, 0, 0), in a fill or a line, is painted in its second colour,
  `FillBkgnd`, with `FillBkgndTrans`.
* White (255, 255, 255) in a fill is painted in its first colour, `FillForegnd`, with `FillForegndTrans`. A white line stays white.
* Every other colour stays the pattern's own, gray too, and the shape's transparencies do not touch it. A colour that a shape of the
  pattern inherits counts like one it names.
* A transparency that a shape of the pattern has stays, and is laid over the colour it is given. Nothing is painted between the
  marks. Crossing strokes are laid over one another one by one.
* The copies are **clipped to the fill path**. A line on the left or the lower side of the tile stands on that side of the fill, half
  of it inside. None stands on the right and the upper side, where the fill ends. A shape on a layer with a colour is painted white,
  as any fill there is.
* A repeated tile begins at **the shape's own origin**, the lower-left corner of its box in its own frame.
  Its grid turns and flips with the shape, so the tiles move with the shape and line up between shapes of the same frame.
* One centred copy sits on the middle of the fill's box, and a stretched one fills that box.
* **The tile of a line pattern is the box of the master's one top shape**, its `Width` by its `Height`, with its
  middle on the line. The shape is laid in its own frame, as for a fill: its own turn and flips do not count. With **two or more**
  top shapes it is **the master's page**, as for a fill. Marks that leave the box or the page are drawn whole.
* A pattern that is not scaled is **sized to the line: its box is as high as the line is thick**, and as long as that makes
  it. So a thicker line has larger marks, farther apart. A piece 12.7 mm long and 1.6 mm high is 2.1 mm long on a line of 0.75
  points.
* A pattern that is **scaled** (64) has its own size whatever the line's weight, a unit of the master being a unit of the
  drawing. On a line that a drop beyond
  [the range of eight](#dropping-a-master-on-a-page-of-another-drawing-scale) made, that size is taken times the line's
  `DropOnPageScale`. So a signal line dropped on a page at 1:20 has the marks on paper that it has at 1:1.
* A box with no length takes the page's, and a box with no height keeps the piece at its own size.
* A line takes **as many copies as its whole length holds, to the nearest whole number, spread evenly over
  it from end to end**, corners and all. The line is the shaft, after any line end has trimmed it. Each subpath counts its
  own.
* **Mode 0: copies bent to the line.** At least one, each as long as its share of the line. It follows curves, and is cut
  where the line turns by more than 15 degrees. Each leg ends square and keeps **a gap of half the piece's height** to the
  corner, 0.8 mm for a piece 1.6 mm high. The gap of a scaled pattern is the same whatever the line's weight and the leg's
  length. A leg shorter than its gaps shows nothing, and a line of such legs alone is solid.
* **Mode 16: copies placed and turned as a whole.** At least one, each at its own size in the middle of its share, or as short
  as the share is. It lies on the chord of its share. Where the line turns by more than 15 degrees within the share, it lies
  on the leg its middle is on, and may stand out past the corner or leave a gap at it.
* **Mode 32: one copy over the whole line.** It follows curves, and turns a corner without a gap, its outer lines longer and its
  inner ones shorter.
* **Mode 48: copies on top of the line.** The line is drawn in its own look, and the copies on it are placed as in mode 16. A
  line shorter than half a copy has none, and is a line alone.
* One copy that covers the whole of a closed line is bent round it in every mode, as in mode 32, or with the gaps of mode 0.
* What a master draws in **black takes the line's color, transparency and gradient**. Any other color
  stays, under the line's transparency, so a white part hides the line under it. The color of a layer colors every part.
* **A stroke keeps its own weight.** An outline of the tile with a `LineWeight` above 0 is drawn at that weight on paper,
  whatever the line's weight and the size of the piece. One of no weight takes the line's, and a weight that cannot be read is 0.
  - In a **scaled** pattern, or a scaled line end, a stroke of no weight is a hairline.
  - A scaled pattern on a page with a drawing scale keeps the weights as they are written. No stroke is thinner than the target can
    show.
  - The outlines of a custom line end follow the same rule. DiaCraft's own line ends are drawn by their own rows.
* A compound line draws a line pattern once. Where `.drawio` dashes stand for a pattern, the dashes are as wide as
  the line, whatever weight their strokes have.
* The line's shadow is that of its tiles.
* **The 24 patterns of Custom Line Patterns** begin and end with half of their long dash, or half a dot. So a line of them
  begins and ends with ink, and two copies that meet draw one mark. A pattern of dashes and dots is a group that draws nothing
  itself: its dashes and its dots are members. Each dash is a section of its own, and the dashes have no weight, so that they
  take the weight of the line. A dropped sample of a group draws its dashes at the weight of the group. A drawing that holds an
  earlier copy of such a master keeps it until the pattern is picked or dropped again.
* A pattern master is counted before it is built: at most 64 sections, 1,024 rows, 64 shapes and 4 levels of
  groups.
* The copies bent to one line have at most 500,000 points, and no line and no copy reaches past 10,000,000 inches.
* One shape draws at most **10,000 copies** and 250,000 rows of tiles, and a frame at most 1,000,000 rows of tiles. The copies
  counted are those that reach the part of the fill the target shows, so a window zoomed in on a large fill draws tiles the whole
  page draws plain.
* **A line end goes by one shape or by the page.** A master with **one top shape**, a shape or a group, is laid in
  that shape's own frame, `Width` by `Height`. The shape's pin, `LocPinX` and `LocPinY` there, stands at the end of the line, and at
  the medium size its `Height` is as high as the line is thick. Its own `Angle`, `FlipX` and `FlipY` do not count, nor does its
  place on the page. What stands inside a group keeps its place, turn and flips.
  - With **two or more** top shapes the master's page is the frame: its middle stands at the end of the line, and at the medium
    size its `PageHeight` is as high as the line is thick. A page with no size gives the box round all of them. A guide counts as
    one, though it is not drawn.
  - Marks that stand out of the box or the page are drawn whole.
* **A line stops at the back edge of the box of its end.** A turning end cuts the line at the back edge of the box of
  the master's one top shape, wherever its pin stands in the box. The figure does not count.
  - Each end looks at its own part of the line alone, from its tip to the first corner. Where the box is as long as that part or
    longer, nothing is cut: the part is drawn whole, to its tip. Two ends on one part may stop past one another: what lies between
    is drawn.
  - On a curve the line stops where it is as far from the tip, in a straight line, as the box is long, and the end lies along that
    chord.
  - With two or more top shapes the page takes the place of the box. An upright end cuts nothing.
  - A drawing of an OpenDocument file is drawn as the program that wrote it draws it. Each end, of the list or a master's, cuts back
    along the whole path, over corners and pieces. A line shorter than its ends is not drawn. A master's end cuts at the back of its
    figure there. A mark points from the place where the line stops straight to its tip, so it can lie slanted at a corner or on a
    curve. A line shorter than its mark takes its other end for that place.
  - An older master of DiaCraft's own ends, whose box is as wide as it is high, keeps the back of its figure.
* The copies of a custom line end are counted the same way and in the same counts. A line of several pieces has
  one at the end of each piece. A line with more pieces than the copies allow has line end number 4 at each, with the note.
* A row counts for the path it makes: one row for every 8 pieces of path, and at least one. A line or an arc is
  one row, and a circle two or three. A `PolylineTo` or a `NURBSTo` of thousands of points counts for hundreds, here and in the
  4,000,000 rows of a frame.
* Each build and each copy is charged as work before it is done.
* **The fill paints its foreground and the line is solid** for a `USE` that finds no master whatever the
  letter case, or a master that is not that kind of pattern. So it is for one past the caps or with nothing to draw, a tile
  with no size, or a fill or line past the copies.
* The frame says why, in a picture's and an export's `skipped`. The cell keeps 254 and its formula on every save. **A `USE`
  inside a pattern master is not followed**: that shape paints its own foreground.
* The window, the PNG and printing are one walk, and give the same pixels. SVG and PDF draw the tiles **as
  vector paths through the same walk**, clipped to the fill with a clip path and never as a raster tile. Past a cap the fill is
  solid there too, and the skip is in `skipped`.
* In an `.odg` file a fill pattern is a `draw:fill="bitmap"` fill: the tile drawn to a PNG in the package's
  `Pictures/`, named by a `draw:fill-image` of DiaCraft's own. The picture of a tile that repeats shows what the neighbouring tiles
  draw into its box, so a line on its side is whole where two pictures meet.
* **The picture has no clear part**: another program can draw a clear part of a repeated picture black. Its ground is white, the
  paper, for the pattern paints nothing between its marks. So in another program what stands behind the shape does not show between
  the marks.
* A picture holds the colours of the shapes that wear it. So a save draws one for each pattern and pair of colours, shapes with one
  pair share it, and a save draws at most 256. A fill past that is written as one with no picture.
* The shape's style says the transparency of the whole fill by `draw:opacity`: that of the most opaque colour the marks are painted
  in, and a fainter colour is mixed over white. It says none where that is opaque, and 100% where a style above states a
  transparency. The cells `FillForegnd`, `FillBkgnd` and both transparencies come back from DiaCraft's data. A change of any of them
  draws the picture anew, and so does an edit of the pattern or of how it covers.
* Its `style:repeat` is `repeat` (repeated), `no-repeat` (centred) or `stretch` (stretched). The `USE` formula and the master
  travel in DiaCraft's own data, so DiaCraft reads its pattern back and another program shows the tile.
* A `.drawio` file has dashes and no patterns. A line pattern is written as dashes where all it draws is
  level marks along the middle of its tile with gaps between them, or round dots as high as the box. A dot is a mark of length 0.
  Half a dot that stands flat on an end of the box is a dot about that end.
  A mark that stands out of the box and meets one of the next copy is one mark with it, and marks that leave no gap are no dash.
  A pattern on top of its line must also hide the line in each gap. One copy that is stretched over the whole line is no dash. Any
  other pattern than a dash is written as a solid line. The save counts each such line (`drawio_write_effect_dropped`).
* A line pattern is written in an `.odg` as a solid stroke in the line's colour, the pattern kept in DiaCraft's data, and the
  save says so in words. A bitmap fill another program wrote is read and kept.
* A master whose name is longer than 1,024 bytes has no tile, so its fill is written as any fill with none: its cells in
  DiaCraft's data alone.
* `shape.format` with a pattern master is one undo step with everything else it sets. A master the drawing
  holds already, by its `BaseID`, is used again and never copied twice, also when it was changed.
* A pattern master that is not there, or is of another kind, is refused. So are one given with `fill_pattern`, with `pattern` or
  `dash_style` for a line, or with the number or the marker of the same line end. Nothing changes then.
* A fill pattern master turns a gradient off. A colour picked after it leaves the master in place:
  the colour is the shape's first colour, which the white fills of the tile are painted in.
* A numbered pattern picked after a pattern master ends it, on a fill and on a line. So does a dash style on a line.
* Copy and paste carries the pattern masters a shape's formulas name.
* **The window.** The patterns of the open stencils, DiaCraft's own and stencil files, and then those of the
  drawing stand at the end of these lists:
  * fill patterns: the Format Shape pane's **Pattern fill** grid;
  * line patterns: the pane's **Dash type**, and Home > Line > **Dashes** before More Lines...;
  * line ends: the pane's **Begin Arrow type** and **End Arrow type**, and Home > Line > Arrows > **Begin Arrow** and **End Arrow**.
* A stencil's patterns leave the lists when it is closed. A hidden pattern and one with nothing in it are not offered. A pattern of
  the drawing that is a copy of a built-in one is left out while the built-in one is offered. The lists have none of the drawing's
  patterns while a master window is in front.
* A pattern of DiaCraft's own is drawn from its master. Any other shows itself on a rectangle, on a line or at the end of a line,
  drawn as a page draws it (`Session::pattern_sample`).
* The row of a line pattern that is a line of dashes and dots shows them at one scale for all such patterns, so
  Dashed, Dashed2 and DashedX2 differ as they do on a line. Any other row shows the master's picture four times, side by side.
* **Tiles and icons.** The Shapes window's tile of a built-in line pattern of dashes and dots shows the line, not
  the one piece that its master holds. The six patterns of single dashes (Dashed, Hidden and their sizes) stand at one scale, 96
  line thicknesses to a tile. Each other line type has a scale of its own, at which its X2 form shows one repeat and a quarter and
  its shorter forms more, so a pattern of twice the length has marks twice as long. The icon that DiaCraft writes into a file for a
  line pattern master shows its line the same way, and that of a line pattern that is not built in shows two repeats and a half.
  What a drop or a choice of the pattern does is as before.
* The tile or the row of the pattern every selected shape has is marked. `shape.formatting` names it, by its `NameU`, as
  `fill_pattern_master`, `line_pattern_master`, `begin_arrow_master` and `end_arrow_master`.
* **Not built**: in an `.odg`, a line pattern is solid and a line end is DiaCraft's number 4 for other programs. The Format Painter
  carries no pattern master.

### The patterns of a drawing

A pattern of the drawing is a master whose `PatternFlags` make it a fill pattern, a line pattern or a line end.
These commands do what only a pattern has. For the rest a pattern is a master:
`master.edit` opens it in a window, `master.close` puts the drawing back into it, and `master.rename` names it.

* `pattern.new {kind, name, mode, scaled}` adds an empty pattern as the last master, in one step,
  `New Custom Pattern`. It holds a name, a `BaseID` and a `UniqueID`, the page size and scale that `master.new` gives, and these flags:

  | `kind` | `mode`, the first when left out | `PatternFlags` | with `scaled` |
  | --- | --- | --- | --- |
  | `fill` | `repeated`, `centered`, `stretched` | 4, 4100, 8196 | 16384 more |
  | `line` | `bent`, `straight`, `once`, `on_top` | 1, 17, 33, 49 | 64 more |
  | `line_end` | `turned`, `upright` | 2, 258 | 1024 more |

* It is not hidden, and has no `MasterType`. With no name given it is Pattern, or Pattern with `.1`, `.2` and so on. A name that
  another master holds is refused.
* `pattern.properties` changes the name, the kind, the mode and the scaling, in one step, **Master
  Properties**. A bit of the flags that has no meaning here stays. A change of the kind is refused while something uses the pattern.
  A name that another master holds gets a number, as `master.rename` gives it.
* Shapes name a pattern by `USE`, so every shape that has it is drawn anew after a change of it. A rename leaves the `NameU` that
  a `USE` finds. A cell that names it by `UniqueID` follows that id.
* `pattern.duplicate` adds a copy with a name and a `UniqueID` of its own, in one step, **Duplicate**.
* `pattern.delete` takes a pattern out in one step, **Clear**. **The shapes that have it are not changed**:
  their cells stay, `USE("<name>")` with the value 254. `master.delete` does the same with a pattern, and `master.cut` too.
  * Without the pattern a fill is solid in the shape's own color, a line is solid, and a line end is none. So it is in the window,
    in print, in every picture and in a PDF. The notes of the picture say how many there are.
  * A save keeps the cells. A pattern that gets the same `NameU` later is used by those shapes again.
  * It is refused when a style, a page, another master or a data graphic uses the pattern. A shape that is an instance of it becomes
    a plain shape, as for any master. A pattern that names itself is not its own user.
* **Copies.** `stencil.copy` with `document`, `master.cut` and `master.paste` carry a pattern with its flags and its name, into
  another drawing too.
* A pattern that is open in a master window is neither changed nor deleted.
* **The window.** The menus of Drawing Explorer's folders and rows of patterns run these commands
  ([Drawing Explorer](window.md#drawing-explorer)).
