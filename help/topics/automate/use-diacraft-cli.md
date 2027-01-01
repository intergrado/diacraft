---
id: use-diacraft-cli
title: Run DiaCraft from the command line
summary: Use diacraft-cli to convert and export drawings, run DiaCraft's commands in a script, and set up shell completion, with no window.
keywords: command line, cli, diacraft-cli, terminal, shell, script, batch, convert, export, run, commands, json, automate, automation, completions, man, exit status, headless, simulate, simulation, process, scenario
description: diacraft-cli converts and exports drawings and runs DiaCraft's commands from a terminal or a script, with no window. See the commands, examples and exit codes.
---
`diacraft-cli` is DiaCraft's command line. It runs the same commands as the window, with no window, so a script or a terminal can convert drawings, export pictures and build drawings step by step. It comes with the desktop app.

## Where to find it {#install}

- **Windows:** the installer puts `diacraft-cli` on your PATH. In the zip it is `diacraft-cli.exe`, beside `diacraft.exe`.
- **Linux:** the `.deb` and `.rpm` packages install it for every user. In the tarball it is beside `diacraft`, and the AppImage runs it with `--cli`.
- **A Mac:** it is in the download beside the app. Copy it to `/usr/local/bin` to run it from any terminal. It finds the stencils and dictionaries in DiaCraft.app beside itself, in `/Applications` or in `~/Applications`. With the app in another folder, set `DIACRAFT_STENCILS_DIR` and `DIACRAFT_LANGUAGE_PACKS_DIR` to the folders `stencils` and `language-packs` in its `Contents/Resources`.

The browser version has no command line.

Run `diacraft-cli --help` for the whole list of commands and options, and `diacraft-cli --version` for the version.

## Convert a drawing {#convert}

`convert` writes a drawing as another type, chosen by the ending of `--out`. It is a Save As without the window: the same types, the same rules and the same refusals.

```sh
diacraft-cli convert review.vsdx --out review.diacraft
diacraft-cli convert review.diacraft --out handoff.odg
diacraft-cli convert flow.drawio --out flow.diacraft
```

`--drop-macros` leaves a macro project out of a type that cannot hold one. The file written is never the file read.

## Export a page {#export}

`export` writes one page as a picture, chosen by the ending of `--out`: PNG, JPG, GIF, TIFF, BMP, EMF, WMF, SVG or PDF. An ending of `.emz`, `.wmz` or `.svgz` writes the EMF, WMF or SVG compressed. An ending of `.html` writes every page as one web page, and `.pptx` every page as a slide of a presentation.

```sh
diacraft-cli export review.diacraft --out review.png --dpi 144
diacraft-cli export review.diacraft --page 2 --out page2.svg
diacraft-cli export review.diacraft --out review.jpg --quality 90
diacraft-cli export review.diacraft --part selection --shapes 1,2 --out two-shapes.png
diacraft-cli export review.diacraft --pages all --out review.pdf
```

`--page` counts from 1, and page 1 is the first page that is not a background page. `--dpi` sets the pixels to the inch of a picture made of pixels (96 at first). `--text outlines` writes letters as shapes in an SVG or a PDF, and `--transparent` leaves out the white paper.

`--part content` writes the box round every shape, and `--part selection` with `--shapes` writes the shapes you name. `--size` sets the size in pixels, inches or centimeters. Each type has choices of its own, such as `--quality` for a JPG and `--colors` for a PNG. Run `diacraft-cli --help` to see them all.

A `.pdf` holds one page. With `--pages`, `--view` or a PDF choice it is published, with its links, a contents list and its properties. `--pages all` takes every page that prints, and `--pages 2-3` a range. `--contents-name` names the contents list, `--no-tags` leaves out the accessibility tags and `--pdf-a` writes an archive file. See [Publish as PDF](topic:export-a-drawing#publish-pdf).

## Picture a stencil {#stencil-sheet}

`stencil-sheet` draws all the shapes of a stencil, each with its name under it, in one PNG picture. Give a built-in stencil's id, or the path of a stencil file.

```sh
diacraft-cli stencil-sheet basic --out basic.png
diacraft-cli stencil-sheet my-shapes.vssx --out my-shapes.png --columns 6 --tile 128
```

`--columns` sets the tiles in a row (8 at first), `--tile` the size of a tile in pixels (96 at first) and `--scale` draws the picture larger. `--no-names` leaves the names out, and `--transparent` the white paper. A shape that cannot be drawn leaves an empty frame with its name.

## Run a process {#simulate}

`simulate` runs the process that the BPMN shapes of a drawing make, as the window does: see [Simulate a process](topic:process-simulation). Without `--out` it prints one table, with a tab between the cells. With `--out` it writes a workbook (`.xlsx`), or one table as a `.csv` or `.tsv` file.

```sh
diacraft-cli simulate orders.diacraft
diacraft-cli simulate orders.diacraft --list
diacraft-cli simulate orders.diacraft --scenario "Two clerks" --table resources
diacraft-cli simulate orders.diacraft --out results.xlsx
```

`--table` picks `processes`, `elements` (at first), `resources` or `run`. `--level` takes 1, 2 or 3, and `--page` counts the pages as `export` does. `--list` prints the drawing's scenarios.

How the run ended and how long it lasted go to standard error. A process that cannot run is refused, and each shape that stops it is named. Ctrl+C stops a long run.

## Run commands {#run}

`run` runs DiaCraft's commands in order, in a session of its own, and prints one line of JSON for each. Start with `file.new` or `file.open`:

```sh
diacraft-cli run --cmd file.new --cmd shape.drop --params '{"master":"rectangle","page":1,"x":3,"y":3}' --cmd file.save_as --params '{"path":"box.diacraft"}'
```

`--commands steps.jsonl` reads the steps from a file, one JSON object a line, and `--commands -` reads them from standard input. `diacraft-cli commands` lists every command with its parameters, and whether it can run now. The commands that read DiaCraft's help are in [Ask for help from a program](topic:help-from-programs).

## Read the result {#result}

Each command prints JSON on standard output, and nothing else goes there. Messages for people and the log go to standard error.

| Exit status | Means |
|---|---|
| 0 | It did what was asked. |
| 1 | A step failed, or a file could not be read or written. Standard error says why. |
| 2 | The command line needs correcting. Nothing ran. |

A convert prints what the new file keeps in DiaCraft's own way and its warnings. An export prints what the page left out or drew approximately. See [Save in another format](topic:save-across-formats).

## Your settings {#settings}

`run` and `mcp` read and save your DiaCraft settings, as the window does. Set `DIACRAFT_NO_PREFS` to leave them alone, as a script usually should. `DIACRAFT_CONFIG_DIR` names another folder for them.

## Completion and manual pages {#completions}

`diacraft-cli completions` writes the completion script of your shell (`bash`, `zsh`, `fish`, `powershell` or `elvish`), and `diacraft-cli man` writes the manual pages. The `.deb` and `.rpm` packages install both.

```sh
diacraft-cli completions bash > ~/.local/share/bash-completion/completions/diacraft-cli
diacraft-cli man diacraft-cli-export | man -l -
```

## More {#more}

`diacraft-cli mcp` lets an AI agent use DiaCraft: see [Connect an AI agent over MCP](topic:agents-and-mcp). The command line's full reference is on DiaCraft's public repository: [The command line](https://github.com/intergrado/diacraft/blob/HEAD/docs/cli.md), with every command in [Editing commands](https://github.com/intergrado/diacraft/blob/HEAD/docs/editing-commands.md).
