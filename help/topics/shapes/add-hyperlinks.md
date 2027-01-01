---
id: add-hyperlinks
title: Add hyperlinks to shapes
summary: Give a shape, several shapes at once, or a page a link to a web page, a mail address, a file or a page of this drawing, and follow it.
keywords: hyperlink, hyperlinks, link, links, address, sub-address, URL, web, mail, page, zoom, browse, local file, relative path, several shapes, Ctrl+K, off-page reference, continue on another page, link of a page
site: no
---
A hyperlink belongs to a shape or to a page. A shape can hold several, and a link can go to a web page, an FTP or mail address, or a page or a shape of this drawing. Use [Link](ctl:HyperlinkInsert) on the Insert tab, or press [Ctrl+K](key:Cmd+K).

## Link one shape {#one}

1. Select the shape.
2. Choose **Link**. The Hyperlinks dialog lists the shape's links. A shape with none starts with one empty row, named **Hyperlink1**.
3. Type the **Address**, such as `https://example.org`. For a page of this drawing, leave the address empty and choose **Browse...** beside the **Sub-address**: see [Link to a place in this drawing](#picker).
4. Type a **Description** if you like: it is the link's name.
5. Choose **OK**.

To link to a file, choose **Browse...** beside the **Address**, then **Local File...**. Pick the file in the **Link to File** window and choose Open. Its full path goes into the Address, and nothing is opened.

The browser version cannot give a file's path, so **Local File...** is grayed there. Ctrl and click does not open a link to a file: see [Follow a link](#follow).

In the dialog, **New** adds a row, **Delete** takes the chosen link away, and **Default** makes it the link a click follows. A row with no description, address or sub-address is named by its place: **Hyperlink2** for the second row. OK saves the whole list as one step of Undo, and **Cancel** changes nothing.

## Link to a place in this drawing {#picker}

**Browse...** beside the **Sub-address** opens the **Hyperlink** window.

1. Choose the **Page**. The window starts on the first page, or on the page the Sub-address already names.
2. To go to one shape of that page, type its name in **Shape**, or `Sheet.` and its number, such as `Sheet.7`.
3. Choose a **Zoom** if you like: 50%, 75%, 100%, 150%, 200% or 400%. With **Default Zoom**, following the link keeps the zoom you have.
4. Choose **OK**. The Sub-address now reads the page's name, or the page's name and the shape's after a `/`.

**Cancel** changes nothing. If the page has no shape of the name you typed, the link shows the page and the status bar says so.

Browse... lists this drawing's pages, so it opens only while the Address is empty, a zoom such as `?zoom=150`, or this drawing's own file. Otherwise type the Sub-address, or clear the Address first.

A link to a page follows the page's name. Rename the page, and the Sub-address of the link reads the new name. This holds for a name you type in the Sub-address too, when it names a page of this drawing. A link that has an Address keeps its Sub-address as typed.

## Continue on another page {#continue}

A diagram that does not fit on one page goes on with an off-page reference: a shape on each page, each linked to the other.

1. Drag **Off-Page Reference** from Basic Flowchart onto the page. The **Off-Page Reference** dialog opens.
2. Under **Connect to**, keep **New page** and type its **Name**, or choose **Existing page** and pick the page from the list.
3. Leave **Put an off-page reference on that page** and **Link the two shapes** ticked, or clear one.
4. Tick **Keep the text of both shapes the same** when both references should always show the same text.
5. Choose **OK**. You stay on your page. One Undo takes away the shape and everything the dialog made.

**Cancel** keeps the shape, with no link. With the first box cleared, no second shape is made, and the shape links to the page.

Double-click a linked reference to go to the other page, where the other reference is selected. Double-click that one to come back. Ctrl and click goes there too, with no shape selected. To edit the text of a linked reference, press [F2](key:F2).

To take a link away, choose **Link**, pick its row and choose **Delete**. A double-click then opens the text again. To part two references marked to keep the same text, delete the row `User.DiaCraftTwin` in the ShapeSheet of either shape.

A program uses the command [shape.link_off_page](cmd:shape.link_off_page) and sees no dialog.

## Link several shapes at once {#several}

1. Select all the shapes that need the link.
2. Choose **Link**. The dialog says how many shapes it is for, and starts on one new row.
3. Type the address, choose OK.

Every shape gains the link, in one step of Undo, named **Insert Hyperlinks**: one Undo takes the link away from all of them.

The links the shapes already hold are kept. The new link goes after them, so a shape that had a link now has two. If you mark the new link **Default**, it becomes the default of every shape.

The dialog does not show the links the shapes hold. To change or remove one, select that shape alone and choose Link.

A shape on a locked layer cannot be selected, so it is not linked. If a layer is locked while the dialog is open, its shapes are skipped when you choose OK, and the status bar says how many were.

A program can give links to several shapes with the `hyperlink.add` command, with no dialog: [hyperlink.add](cmd:hyperlink.add).

## Links of a page {#page}

A page can hold links of its own, that belong to no shape. They show no mark on the page.

- **Add one:** copy a file or an address, click an empty part of the page, and choose [Paste as Hyperlink](topic:copy-and-paste#paste-hyperlink).
- **See and follow them:** right-click an empty part of the page. The menu lists the page's links by name.
- **Change or remove them:** choose **Edit Hyperlinks...** in that menu, or [Link](ctl:HyperlinkInsert) with nothing selected. The Hyperlinks dialog opens on the page's links.

On a page with no links, **Link** needs a shape. A background page has links of its own: go to that page to see them.

A drawing saved as `.vsdx`, `.odg` or `.diacraft` keeps the links of its pages. A `.drawio` file has no place for them, and the save says how many it left out.

## Follow a link {#follow}

With no shape selected, hold Ctrl and click a shape that has a link. While another shape is selected, Ctrl and click only adds the shape to the selection. When you present a drawing, a plain click follows a link.

Or right-click the shape: its menu lists the shape's links by name, and you choose one. Then comes **Edit Hyperlinks...**, which opens the dialog.

- A link with no description is listed by its address. A link marked **Invisible** is not listed. A link with a lower **SortKey** comes first.
- A link to a page of this drawing shows that page, and a link to a shape also selects it.
- A link with a zoom shows the page at that zoom, with the shape it names in the middle of the window.

A web, FTP or mail address opens in your web browser. A browser decides what to do with a mail or FTP address, so it may pass a mail address on to your mail program. In the browser version the address opens in a new tab.

A drawing is a file from somebody else, so DiaCraft opens only some addresses, and only when you click:

- Web (`http`, `https`), FTP (`ftp`, `ftps`) and mail (`mailto`) addresses, and the pages and shapes of this drawing. A link to a file or to another program is never followed, so a drawing from anywhere cannot start a program. DiaCraft says where the link goes: open the file in your file manager, or copy its address from the Hyperlinks dialog.
- DiaCraft does not open an address with a backslash, a line break or an invisible character, or one that no browser can read. Nor does it open an address or sub-address longer than 4,096 characters.
- Nor does it open a web address with a user name before the site, such as `https://example.com@other.example/`: it shows one name and opens another. An FTP address keeps its user name.

The status bar says why an address was not opened. If no web browser can be started, it says so with the address: click those words to copy the address.

Opening a drawing, pointing at a shape and recalculating never open an address. A program that drives DiaCraft opens none either: [window.followLink](cmd:window.followLink) answers the address and does not open it. To let that command open addresses, start DiaCraft with `--control` and `--automation-open-links`. Nothing in the window or the program's commands can turn that on.

## Limits {#limits}

In the **Browse...** menu of the Address, **Internet Address...** is grayed. In the Zoom list, **Page** and **Width** are grayed. The box **Use relative path for hyperlink** is grayed. With several shapes selected, the dialog only adds links.
