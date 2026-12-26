---
id: files-in-the-browser
title: Files in the browser version
summary: How the browser version opens, saves and exports files: your browser's file chooser, downloads, the name card, and closing the window.
keywords: browser, web, web app, online, download, downloads, upload, open, save, file chooser, name, drop, close window, own window, install, ctrl+w, ctrl+o, memory, tab
description: In DiaCraft's browser version, open files with your browser's chooser or a drop, save and export to your downloads or a file you choose, and keep your work.
---
The browser version of DiaCraft works on the same files as the desktop app. Your drawing stays on your own computer: it is in the page while you work, and nothing is sent anywhere.

When you first open the New page, the pictures of the templates arrive a moment later. Until then, and if they cannot be fetched, a tile shows a simple drawing.

## Open a file {#open}

Press [Ctrl+O](key:Cmd+O), or choose **Open** in the File view. Your browser's file chooser opens; choose a drawing, a template or a stencil file, and DiaCraft opens it as the desktop app does. The File view closes when you have chosen.

You can also drop files from your file manager onto the page. A drawing opens. A picture is placed where you let it go, on the page on view. One drop takes at most eight files.

If you open a file just after the page has started, a card may say **Loading the list of shapes for** and the file's name. The file opens when the list has come, so that its shapes are known as shapes of their stencils. **Cancel** opens nothing.

If the list cannot be loaded, DiaCraft says so and opens nothing. Check the connection and open the file again.

The browser version has no Open page and keeps no list of recent drawings. [Open Stencil](cmd:shapes.openStencil) in the Shapes window also shows the browser's file chooser.

If the browser has too little memory for a file, DiaCraft says so and keeps your open drawings. With several drawings open, close one, or close other browser tabs, or open a smaller file. Closing a drawing makes room for the next one; it does not give memory back to the browser.

Each drawing you open has a tab of its own, and you can drop several files at once. See [Work with several drawings at once](topic:several-drawings).

## Save a drawing {#save}

[Save](cmd:file.save) and [Save As](cmd:file.save_as) save the drawing in the same types as on the desktop, and ask the same questions.

- **Where your browser lets DiaCraft ask for a file,** its own Save dialog opens: choose the place, the name and the type there. Then the file is written where you chose.
- **Otherwise the browser downloads the file.** A card asks for the name and, where there is a choice, the type. Choosing a type changes the name's ending. Your browser saves the file to its downloads folder, under the name you give.
- **A name that changes.** A very long name is shortened, and keeps its type. A character that a file name cannot hold, such as `/`, becomes `_`. The card shows the name the file will have, and why, before you save. If a drawing you opened has such a name, DiaCraft says the new name when your browser downloads the file.

After the save, DiaCraft says what happened: the browser downloaded the file, or it was written to the file you chose. If the file could not be written where you chose, the browser downloads it instead, and DiaCraft says so.

The drawing counts as saved only when the browser has written the file or started the download. Until then it stays open with its changes.

While the browser is saving, DiaCraft starts no other Save, Save As, Open or New, opens no dropped file, and switches or closes no tab. If you ask for one, it tells you which drawing it is still saving. Wait and ask again.

DiaCraft asks about unsaved changes before it closes a drawing or the window. If you choose **Save** there, the close follows when the save has finished. Open and New ask nothing: each drawing gets a tab of its own.

If the save fails, or the browser gives no answer in 30 seconds, DiaCraft says so. Your drawing stays open with its changes, and you can save it again.

A save that DiaCraft has given up on writes nothing. Your browser may ask about the file, for example *Save changes to ...?*. If you answer only after DiaCraft has said the save did not finish, the file stays as it was. A download that your browser has already started cannot be called back.

When you save a `.drawio` diagram you opened under the name of its own file, DiaCraft asks first: *Use the name ... again?* The browser may keep both files under that name, or replace the one you opened, and DiaCraft cannot tell which. Choose **Use this name** or **Cancel**.

## Export and print {#export}

[Export](cmd:file.export) and printing to a PDF hand the file over the same way: written where you choose, or downloaded. See [Export a drawing](topic:export-a-drawing) and [Print a drawing](topic:print-a-drawing).

## My Shapes {#my-shapes}

The window's My Shapes rows are grayed: commands reach My Shapes, as [My Shapes](topic:my-shapes) says. The stencils you keep in My Shapes are saved in the browser's own storage for this site, as text, up to 2 MiB.

Your settings have 1 MiB of their own beside them. A stencil that would take My Shapes past 2 MiB is not saved, and DiaCraft says so. Nothing is sent anywhere.

Clearing this site's data in your browser removes your stencils. To keep a copy, choose [Save Stencil As](cmd:stencil.save_as) with a file name, and your browser downloads the file. See [My Shapes](topic:my-shapes).

## Keep your work {#unsaved}

Save a drawing before you close or reload the tab. The browser asks first when any open drawing has unsaved changes.

DiaCraft also copies each drawing with unsaved changes into your browser's own storage, every two minutes at first. If the tab closes or the browser stops, open DiaCraft again in the same browser: a list offers the drawings. See [Recover work after an unexpected close](topic:reopen-drawings#recovery). A drawing that is open in another tab is not in the list.

- **How often**: set the minutes, or turn the copies off, in [File, Options, Save](topic:options#save).
- **How long they stay**: a copy goes when you save or discard the drawing, after 30 days, or when you clear this site's data in your browser. A private window drops its copies when you close it.
- **No room**: when your browser has no room for a copy, or keeps no data for the page, DiaCraft says so once.

A copy is no save. The changes after the last copy are lost with the page, and your browser may clear its storage. Save often, and keep your files somewhere you can find them again.

## Close a tab or the window {#close}

Where the page gets it, [Ctrl+W](key:Cmd+W) (Command+W on a Mac) closes the tab in front, after the question about its changes. A browser keeps Ctrl+W in its own tabs: choose the cross on the drawing's tab there.

With one tab, the key is [Close Window](cmd:app.closeWindow). It asks about the unsaved changes of every open drawing, and then closes the window. It works in the File view and while you type a label too.

A tab that the browser did not open for DiaCraft may stay open: then the status bar says to close it with the browser's own button or key.

## A window of its own {#own-window}

In a browser tab, the browser keeps some keys for itself. Some browsers can give DiaCraft a window of its own, where DiaCraft gets those keys.

On the File view's Home page, under **In a window of its own**, choose [Open in Its Own Window](cmd:app.ownWindow). Where your browser does not offer it, the button is grayed, and its tip says how to do it in your browser.

Your settings and your My Shapes stencils are kept in the browser's own storage for this site. See also [Troubleshooting](topic:troubleshooting#keys).
