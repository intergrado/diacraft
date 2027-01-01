---
id: styles
title: Define, apply and delete styles
summary: Make a style that holds text, line and fill formats, give it to shapes, rename it or delete it in the Define Styles dialog.
keywords: styles, style, define styles, based on, includes, text style, line style, fill style, apply style, delete style, rename style, hidden style, preserve local formatting
description: Make styles in DiaCraft that hold text, line and fill formats, give them to shapes, then rename, hide or delete them in the Define Styles dialog.
---
A style holds text, line and fill formats that shapes can share. To open the dialog **Define Styles**, right-click **Styles** or a style in [Drawing Explorer](topic:drawing-explorer) and choose **Define Styles...**.

## Make or change a style {#define}

1. Type a new name in **Name**, or choose a style from the arrow next to it.
2. Choose the style it is **Based on**, and tick what it **Includes**: **Text**, **Line** and **Fill**.
3. Choose **Text...** for its letters and paragraphs, or **Shape...** for its line and fill.
4. Choose **Add** for a new style, or **Change** for a known one. The dialog stays open.

## Give a style to shapes {#apply}

With shapes selected, **Name** shows the style of the first, and **Apply** stands where **OK** does. **Apply** saves the style, gives it to the selected shapes and closes the dialog. With no shape selected, **OK** saves the style and closes.

The style gives what is ticked in its **Includes**, and also replaces the look that a stencil gives its shapes. With **Preserve local formatting on apply** ticked, a shape keeps the formats you gave it. It also keeps those its stencil sets, but for the ones that follow the theme.

## Rename, hide or delete a style {#delete}

**Rename...** changes the name. A style marked **Hidden style** stays in Define Styles and in Drawing Explorer, and is left out of the lists that offer styles.

**Delete** gives the shapes and styles that have the style to the style it was based on. They keep their own formatting. Built-in styles stay. In Drawing Explorer, **Delete Style** does the same.

While the drawing's styles are protected, no style is made, changed, renamed or deleted, and a shape may still take one. See [Protect the document](topic:locked-shapes#document).
