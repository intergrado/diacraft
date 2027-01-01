---
id: control-channel
title: Drive the window from a program
summary: Turn on DiaCraft's control channel so that a program, a test or an agent on this computer can run commands in the window you see and look at it.
keywords: control, control channel, control port, port, automate, automation, script, program, test, agent, remote, drive, window, several drawings, json, socket, tcp, localhost, screenshot, --control, 7997
description: Start DiaCraft with --control to let a program, a test or an agent on this computer run commands in the window you see, look at it and take screenshots.
---
DiaCraft's control channel lets a program drive the window you see: run its commands, read the drawing and the window, send clicks and keys, and take screenshots. Tests use it, and so does an AI agent that works in the window ([Connect an AI agent over MCP](topic:agents-and-mcp)).

## Turn it on {#start}

The channel is off unless you start DiaCraft with it, naming a port:

```sh
diacraft --control 7997
```

The variable `DIACRAFT_CONTROL_PORT` names the port too. A window started this way is a program of its own: a file you double-click never opens in it. The channel listens only on this computer's own address, `127.0.0.1`, so another computer cannot reach it. It ends when the window closes.

> The channel has no password: any program on this computer can connect and run any command. It can open or save any file you can that is not on a network share or a device path. Turn it on only while you use it, and keep its files to folders as below when what drives it is not yours.

If another program already uses the port, DiaCraft starts without the channel and the status bar says so. Start it again with another port.

## Keep its files to folders {#folders}

Start the window with folders, each flag followed by a folder:

```sh
diacraft --control 7997 --automation-read-root ~/drawings --automation-write-root ~/out
```

The channel's requests then open files only from the read folders, and save, export, print and take screenshots only into the write folders. A path outside is refused in words. What you do yourself in the window, with its own Open, Save As, Export and Print, is not limited.

## What a program can do {#methods}

A program sends one JSON object a line and gets one answer a line. It can:

- run any command of DiaCraft, and list them with what each takes;
- read the drawing, and the window's state: the tab on view, the selection, the open panes and dialogs;
- find the window's controls by name, and send clicks, drags, keys and text;
- take a screenshot of the window as a PNG file.

A command run this way does what the same control does in the window, and a change is one step you can undo. A program's commands open no dialogs.

## Work in a drawing you are not looking at {#drawings}

A request works on the drawing in front. With several drawings open, a program can name another one by its number, which the window's state lists. DiaCraft changes that drawing where it is: it stays behind, and what you look at stays as it was.

- Commands that work on the screen, such as zoom, the tools and the panes, are refused for a drawing behind. The program shows the drawing first.
- [Open in a New Tab](cmd:window.openDrawing) opens a drawing in a tab of its own, and answers with its number.
- With `file.new` and `file.open` the drawing takes the place of the one in front.
- What is copied in one drawing can be pasted in another.

## What a program cannot do {#limits}

- **Open a web or mail address.** Only your own click on a link does. Start the window with `--automation-open-links` to let a program's command open them.
- **Start your browser.** When it saves a web page, the file is written. Only your own click on **OK** opens it in the browser.
- **Delete a file for good.** When the bin cannot take a file, only your own press of **Delete permanently** deletes it.
- **Add to your list of recent drawings.** Drawings it opens and saves are not put on it.

## The app's own options {#options}

The window program takes `--control`, the two folder flags, `--automation-open-links`, `--lang`, `--new-window`, `--reset-graphics` and the drawing to open. `diacraft-cli man diacraft` writes its manual page, and `diacraft-cli completions` writes the completion of its options with `--program diacraft`: see [Run DiaCraft from the command line](topic:use-diacraft-cli#completions).

The full description of the requests and answers is on DiaCraft's public repository: [Control protocol](https://github.com/intergrado/diacraft/blob/HEAD/docs/control-protocol.md).
