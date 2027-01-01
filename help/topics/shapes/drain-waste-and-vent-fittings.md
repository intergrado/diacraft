---
id: drain-waste-and-vent-fittings
title: Drain, waste and vent fittings
summary: Draw a drain, waste and vent layout to scale: pick each part, its size and its material, join the parts end to end, and see them from the side or from above.
keywords: plumbing, drain, waste, vent, dwv, fitting, pipe, sewer, bend, elbow, tee, wye, sanitary tee, test tee, 1/8 bend, combo, trap, cleanout, reducer, coupling, cap, closet flange, branch size, join, connect
site: no
---
The stencil **Drain, Waste and Vent Fittings** holds plumbing parts drawn to scale. They are a pipe, six bends, the tees and wyes, a coupling, a reducer, a cleanout, a cap, a P-trap and a closet flange. A part takes its shape from its nominal size.

## Start

The template **Drain, Waste and Vent Plan** starts a drawing with the page, the scale and this stencil: see [start a drawing from a template](topic:start-from-template). To open the stencil in a drawing you have:

1. In the Shapes window, choose **More Shapes**, then **Maps and Floor Plans**, then **Building Plan**, then **Drain, Waste and Vent Fittings**.
2. Drag a part to the page.

To see each part first, choose the stencil in [All stencils and their shapes](topic:stencils-all#building-plan).

The pipe, the 1/4 and 1/8 bends, the sanitary tee, the wye and the P-trap are its Quick Shapes. A part is made for a drawing at 1 inch to 1 foot in US units, or 1 to 20 in metric units; see [drawing scales](topic:drawing-scales).

## Size

1. Right-click a part and choose **Size**, or change **Size** in its Shape Data.
2. On a tee, a wye or the combination, choose **Branch Size** for the branch. A branch is never larger than its run, so larger sizes are grayed.
3. On a reducer, choose **Small End Size**. The small end is always smaller than the large one.

Sizes are nominal: 1-1/4 to 8 in, or DN 32 to DN 200. Not every part comes in every size.

A part names itself from its sizes, its type and its material, such as `3 x 3 x 2 in Wye, PVC`. The name is the **Part** row of Shape Data; type your own words to replace it.

## Join two parts

1. Drag a part from the stencil and drop it with the pointer on a free end of another part. It turns to that end, takes its size, material and service, and stays joined.
2. Or drag a part that is on the page until one of its ends is beside a free end. It joins there and takes the size.

A joined part follows the other when that one moves, turns or changes its size. To take it off, drag it away.

- A **pipe** stretches between the parts at its two ends. Drop a fitting on the free end of a pipe, or drag the end of a pipe to a fitting.
- A part that does not come in the size of the other end joins at its own size, and a note asks for a reducer between the two.
- Change the size of a joined part, and a note says which of its ends no longer match. No other part changes.
- A part with a move or a rotation lock, or on a locked layer, stays where you put it. Others can join it.

## Put a tee into a pipe

1. Drag a sanitary tee, a double sanitary tee, a vent tee, a test tee, a wye, a double wye, the combination or a coupling from the stencil.
2. Drop it with the pointer on a pipe, away from its ends.

The part takes the pipe's size, material and service and is cut into it. The pipe stops at one face of the part, and a second pipe with the same data runs on from the other. The part turns to the pipe's lower end, with its branch up where it can; **Swap Sides** puts the branch on the other side.

Where the part does not fit between the pointer and the two ends of the pipe, or lacks the pipe's size, nothing is cut and a note says why. One Undo takes back the drop and the cut.

## Without the mouse

1. Choose a tile in the Shapes window and press [Ctrl+Enter](key:Cmd+Enter) to drop it.
2. Move the part with the arrow keys until one of its ends is near a free end.
3. Open the part's shortcut menu and choose **Join to Nearest End**. It joins the nearest free end within 2 in on paper, and a pipe glues the nearest of its own free ends.

**Join by Next End** holds a joined part at the same place by its next free end. **Let Go** takes it off where it stands. To put a fitting in a pipe without cutting it, join the fitting to a pipe's end and a second pipe to the fitting.

## Count what to buy

1. Choose Review, then [Shape Reports](ctl:ShapeReports).
2. Choose **Inventory**, then **Run**.

Each pipe and fitting counts by its **Part** text, such as `3 in Sanitary Tee, PVC`, so parts with the same text share a row. A part whose text you clear counts by its name. Pipes count by pieces; the length of each stands in its Shape Data.

## Material and service

- **Material** is PVC, ABS, Cast iron or Copper, or words of your own. It sets the fill. Every material is drawn with the same measures.
- **Service** is Drain, Waste or Vent. A vent has a dashed outline. The vent bend and the vent tee start as Vent, the P-trap as Waste.

A fill or a line style that you choose yourself replaces these looks.

## Views

A floor plan shows some parts from above. Right-click a part and choose **View**:

- The 1/4 bends: **From the Side**, **Inlet Toward You** or **Inlet Away From You**.
- The tees, the combination, the P-trap and the closet flange: **From the Side** or **From Above**.
- The cleanout: **From the Side** or **From the End**.

The other parts lie flat in a plan and look the same.

## Turn and swap

- **Swap Sides** puts the branch, or the outlet, on the other side.
- **Turn 45°** turns a fitting about its middle; the rotation handle turns it to any angle. No handle resizes a fitting.
- A pipe has two ends. Drag them to the length you want; its thickness follows its size, and Shape Data shows its **Length**.
- **Show Size Label** shows or hides the size on a part. A pipe shows it from the start.

> The drawing is for layout. Some parts with a smaller branch differ from those you can buy, so cut pipe by the maker's table.
