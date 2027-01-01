---
id: calendars-gantt-timelines
title: Calendars, Gantt charts and timelines
summary: Build calendars, Gantt charts, PERT task boxes and timelines from the four Schedule stencils, and change their dates in their dialogs.
keywords: calendar, month, week, year, day, appointment, event, gantt, task, milestone, link, indent, outdent, timeline, interval, pert, schedule, dates
site: no
---
Four stencils under **Schedule** build plans on a page: **Calendar Shapes**, **Gantt Chart Shapes**, **PERT Chart Shapes** and **Timeline Shapes**. Open them from **More Shapes**, then **Schedule**. Every date is a day of the calendar: type it as year, month and day, like 2028-02-01.

To see each shape first, read [Schedule stencils](topic:stencils-schedule).

## Calendars {#calendars}

Drag **Month**, **Week**, **Multiple week**, **Day**, **Thumbnail month** or **Year** onto the page. The calendar is built for today's month, week, day or year, and the **Calendar** dialog opens. Today is the day in your computer's time zone.

- **Month** and **Thumbnail month**: the month and the year.
- **Week**: the first day. **Multiple week**: the first and the last day, at most 371 days.
- **Day**: the date. **Year**: the year.
- **Weeks begin on**: the day each week row starts with.
- **Shade weekends**: tints Saturdays and Sundays. **Show the title**: the band with the month and year.
- **Language of the names** (thumbnail month and year): the language of the month and weekday names.

Click **OK** to build the calendar again with what you chose: one step that [Ctrl+Z](key:Cmd+Z) takes back. **Cancel** keeps the calendar as the drop built it. To change a calendar later, right-click it and choose **Configure...**.

In this dialog and the others of the Schedule stencils, a number box that holds anything but a number keeps the dialog open and says which box it is.

Drop an **Appointment** or a **Multi-day event** on a day of a calendar: it takes that day. Its dialog sets the subject, the place, the date and the times. A new first or last day makes a multi-day event as wide as the days it lasts. One that runs over the end of a week stops at the week's end.

The words of an appointment or an event follow its Shape Data: change the subject or a time there, and the words change with it. Words that you type over them stay. The 32 small pictures (Clock, Note, Travel-air, Birthday, Sunny and the others) mark a day. **Moon phases** shows the phase you pick on its menu.

## Gantt charts {#gantt}

Drag **Gantt Chart frame** onto the page. A chart of five tasks over two weeks is built, and the **Gantt Chart** dialog opens:

- **Tasks**: how many tasks, up to 200.
- **Timescale starts (YYYY-MM-DD)** and **Timescale ends before (YYYY-MM-DD)**: the days the timescale shows, at most 400 cells in a row.
- **Working days**: the days that are not shaded as days off.
- **Working day starts (hour)** and **Working day ends (hour)**: the hours of a working day.
- **Lower timescale row** and **Upper timescale row**: days, weeks, months or years.
- **Durations in**: days or weeks.

Each task is a row with its number, its name, start, finish and duration, and a bar over its days. A task with no duration is drawn as a milestone. Right-click a task's bar, row or text to work on it:

- **Link Tasks**: the task starts the day after the task above it finishes, and a line joins them. If a task it already follows finishes later, it starts after that one. Tasks linked after it move later where they need to.
- **Unlink Tasks** takes the task's links away. A copy of a link line is the same link, and the next change to the chart draws one line for it.
- **Indent** makes the task a subtask of the one above, and **Outdent** moves it back. After **Outdent** or **Delete Task**, a task that would be more than one level below the task above it moves up.
- **New Task** adds a task under it, and **Delete Task** deletes it with its row and its links.
- **Scroll To Task** moves the timescale to the task's start. The scale cells also scroll one unit left or right, and to the start or the finish of the tasks.

Drag the frame to move the whole chart. After you change the size of the frame, open **Options...** and click **OK** to build the chart in it again.

Each command builds the chart again as one step. To change a task's dates, open its Shape Data, then right-click the frame and choose **Options...** and **OK**: the chart is built again from what its tasks hold.

In Shape Data you can also type a task's **Duration**: a number of days, or `1h`, `1d`, `1w` or `1m`. When the chart is built again, the finish follows from the start. If you changed the finish too, the finish counts. A duration that DiaCraft cannot read is refused, and nothing changes.

## Timelines {#timelines}

Drag **Block timeline**, **Line timeline** or **Cylindrical timeline** onto the page. The timeline runs from the first day of this month for six months, and the **Timeline** dialog opens:

- the start and the finish;
- how often the marks are: days, weeks, months, quarters or years, at most 100 marks;
- the day weeks begin on, and the month the fiscal year begins in;
- **Show dates as**: the form of the dates, like 28 Nov 2026 or 2026-11-28. The milestones and intervals on the timeline show theirs in it too.

To open the dialog later, right-click the timeline and choose **Configure Timeline...** or **Change Date/Time Formats...**.

Each mark shows its date. When you move, resize or turn a timeline, its marks, milestones and intervals go along and stand at their dates. A locked one stays where it is, and the status bar says so.

Drop a milestone or an interval on a timeline: it takes its date from the place it lands. Drag it along the bar, and it takes the date of its new place:

- An interval that you move keeps its length in days.
- Drag an end of an interval, and that end takes the date of its place.
- A milestone or an interval that you drag off the bar keeps its dates.

The **Today marker** stands on today's date, and **Elapsed time** runs from the timeline's start to today.

Right-click a timeline, a milestone or an interval to change its form: a block or a line, a diamond or a pin, a bracket or a block.

**Interim Markings** on the menu of a timeline sets how its marks look, where they stand, and whether the dates stand above, inside or below. No tick crosses a date:

- The start and the finish stand a little further from the bar than the dates between them.
- A long date breaks into lines where the next mark is close.
- A date with no room beside its neighbors is left out, and its tick stays. It comes back when you make the timeline longer.
- Inside a bar too narrow for its dates, they stand below it.

A milestone and an interval show their date over their description. **Show Date**, **Show Description** and **Description Placement Above Date** on the menu change that. An interval holds its words in its block when they fit, and over it when they do not.

Drag the yellow handle to put the words elsewhere. The line of a milestone follows them, and its menu then checks **Manual Caption Position**. Choose **Automatic Caption Position** to put them back.

**Middle Milestone Position** on the menu of a milestone puts its marker in the middle of the bar, and **Automatic Milestone Position** puts it on the edge. **Arrowhead** on the menu of a timeline puts a head at its start, its end or both.

Timelines, milestones and intervals of an older drawing keep the look they have. Drop new ones to get the look that this section describes. A timeline gets new marks when you configure it.

The **Synchronized milestone**, the **Synchronized interval** and the **Expanded timeline** take the dates of the nearest milestone, interval or timeline when you drop them. They do not follow it afterwards. On a page with nothing to follow, DiaCraft does not drop them and says why.

## PERT task boxes {#pert}

**PERT 1** has cells for the early start, the duration, the early finish, the late start, the slack and the late finish around the task's name. **PERT 2** has cells for the scheduled and the actual start and finish. Type the values in the cells. Join the boxes with the connectors of the stencil.

## Limits {#limits}

- A date that you change in Shape Data does not move its milestone or interval: move or configure the timeline to put it on its date.
- The dates of a timeline are in English, and have no time of day.
- A multi-day event stops at the end of a week: drag its handles to cover the other days.
- The **Today marker** and **Elapsed time** stay at the day you dropped them.
- A task's dates and duration changed in Shape Data move its bar the next time the chart is built.
- Some menu items are shown grayed and cannot be chosen.
