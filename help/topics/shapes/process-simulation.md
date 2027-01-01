---
id: process-simulation
title: Simulate a process
summary: Run a BPMN process with made-up cases, and see how long they take, where they wait, how busy people are and what the work costs.
keywords: simulate, simulation, simulation view, simulation pane, bpmn, try out a process, run a process, token, scenario, what if, compare scenarios, arrivals, probability, processing time, arrival interval, distribution, resources, waiting time, queue, bottleneck, utilization, cost, duration, warm-up, seed, findings, results, results table, export results, bpsim
site: no
---
A simulation sends made-up cases through the BPMN process you have drawn, before anyone works that way. It shows how many cases take each way, how long they last, where they wait, how busy people are and what the work costs. A run changes nothing in the drawing.

One example goes through the next four parts, from a finished process to two ways of working side by side. The parts after them tell what each value and each result means.

## A first run {#first-run}

A case that goes through the process is called a **token**. Here a token is one request to buy something. The first level follows the tokens and knows no time.

1. Choose File, New, and make a drawing from the template **Purchase Request**, under Flowchart.
2. Choose [Simulation View](ctl:SimulationView) on Process, Simulation. The **Simulation** pane opens beside the page.
3. In the pane, press **New Scenario**. A **scenario** is a named set of the values that a run uses. The level is **Process validation**.
4. Click the start event, **Item needed**. At the foot of the pane, type 100 in **Arrivals** and press Enter.
5. Click **Approved?**. It is a **gateway**: a diamond where a token takes one of several ways. Under **Flows**, type 20 for **No** and press Enter. **Yes** gets the other 80 %.
6. Press [Run](ctl:SimulationRun).

The line under the buttons says "Simulation finished: 100 tokens came in and 100 completed." The results open in tables below the drawing. On the tab **Elements** you find:

| Where to look | Result |
|---|---|
| **Elements**: Review the request, **Tokens completed** | 100 |
| **Elements**: Request declined, **Tokens completed** | 20 |
| **Elements**: Choose a supplier, **Tokens completed** | 80 |
| **Elements**: Invoice paid, **Tokens completed** | 80 |

Each token takes its way by chance, with the shares you gave, so 20 % of 100 is not always 20. The same scenario gives the same numbers in each run.

Look for a step or an end that no token reached. A flow is missing there, or leads to the wrong place.

## Add times {#times}

The second level adds a clock. It shows how long a request takes when nobody has to wait.

1. In the pane, choose the level **Time analysis**.
2. Click **Item needed**, type 30 in **Arrival interval** and press Enter. A request comes in every 30 minutes.
3. Click each task in turn and type its **Processing time**, as in this table. The unit is minutes.
4. Press **Run**.

| Task | Processing time |
|---|---|
| Fill in the request | 10 min |
| Review the request | 5 min |
| Choose a supplier | 30 min |
| Place the order | 10 min |
| Check the delivery | 5 min |
| Pay the invoice | 10 min |

The tab **Processes** has one row, for the pool Company:

| Where to look | Result |
|---|---|
| **Processes**: Company, **Shortest time** | 15 min |
| **Processes**: Company, **Longest time** | 1 h 10 min |
| **Processes**: Company, **Average time** | 59 min |

The shortest time is that of a declined request. A paid one takes the longest.

## Add people and costs {#people-and-costs}

The third level adds **resources**: the people and tools that do the work. A token waits when they are busy. In this example one clerk chooses the supplier and places the order.

1. In the pane, choose the level **Resource analysis**.
2. Click an empty part of the page, so that no shape is selected. The pane then lists the resources of the drawing. Press **Resources...**, type Clerk in **New name**, and press **Add** and **Close**.
3. In the row Clerk, type 1 as **Quantity** and 0.5 as **Cost (USD) per minute**. Press Enter after each.
4. Click **Choose a supplier**. Hold Shift and click **Place the order**, so that both are selected.
5. Under **Resources needed**, press **Add...** and choose Clerk. Each of the two tasks then needs one clerk.
6. Press **Run**.

A request takes 4 h 5 min on average, and 59 min without the waits. The next part shows where the time goes.

## Compare two ways of working {#compare}

Would a second clerk help? Copy the scenario, change one number and run the copy.

1. In the pane, open the menu **...** beside the scenario and choose **Settings...**. Type "One clerk" as the name and press **OK**.
2. Choose **Copy** in the same menu. The copy is made and chosen. Name it "Two clerks" in the same way.
3. With no shape selected, type 2 as the **Quantity** of Clerk and press Enter.
4. Press **Run**.

| Where to look | One clerk | Two clerks |
|---|---|---|
| **Run**: Length, **Value** | 2 d 7 h | 2 d 3 h |
| **Processes**: Company, **Average time** | 4 h 5 min | 59 min |
| **Elements**: Choose a supplier, **Waiting, average** | 1 h 52 min | 0 min |
| **Elements**: Place the order, **Waiting, average** | 2 h 1 min | 0 min |
| **Resources**: Clerk, **Utilization** | 97.6 % | 52.6 % |
| **Resources**: Clerk, **Total cost** | 1,600.00 | 1,600.00 |

One clerk is busy nearly all the time, so the requests queue before both tasks. With two clerks no request waits.

The cost is the same, for a clerk costs money here only while at work. The second clerk is free about half the time, and no result counts what that costs.

The window shows the results of one run at a time. To see two side by side, press **Copy** in the results of each run and paste both into a spreadsheet.

## Read the findings {#findings}

The **Findings** in the pane check the process before a run. Each row says what stops the run, what is missing or what is good to know. Press a row to see its shape. The same sign stands at the shape on the page.

[Run](ctl:SimulationRun) stays grayed while something stops the run, and its tip says what.

**Pause** holds a run, and **Run** goes on with it. [Stop](ctl:SimulationStop) ends it, and its results so far stand.

> The drawing cannot be changed while the view is open. You can still select, zoom, save, print and undo. Choose Simulation View again to close the view and go on drawing.

Another drawing, a page that goes, and Presentation Mode close the view, and closing it ends a run. In the browser version, a run waits while another browser tab is in front.

## Watch a run {#watch-a-run}

Under each step, event and gateway, a small badge counts the tokens that are done there, with a tick. A task also counts the tokens inside it, with a dot. At **Resource analysis** an hourglass counts those that wait, so a queue shows as a number that grows.

Choose **Watch** instead of **Fast** to follow the run. Each token that goes along a flow is then a dot on the line. The slider says how much of the run's time passes in a second. The speed changes what you see, not what the run finds.

- Clear **Show moving tokens** to keep the badges and lose the dots.
- A count of 10,000 or more is written short, such as 12.4k. Rest the pointer on the badge to see the whole number.
- The badges stay until the next run. They are in no print and no export, and they hide when the page is shown very small.

## Scenarios {#scenarios}

Choose a scenario in the list at the top of the **Simulation** pane. Its menu, **...**, has:

- **New**: a scenario with no values.
- **Copy**: a scenario with the values of the chosen one.
- **Settings...**: the name, description, start, duration, warm-up, time unit, currency and seed.
- **Delete**: it asks first when the scenario holds values. Undo brings it back.

In **Settings...**:

- **Duration** says how long a run lasts: see [When a run ends](#run-ends).
- A **Warm-up** is the first part of a run, of which nothing is counted. It lets a queue build up before the counting begins. It is shorter than the duration.
- A new **Time unit** keeps the meaning of the times you have typed. The cost for each unit of time is worked out again.
- The **Seed** is the number that chance starts from. The same seed gives the same result. **New seed** takes another, and shows how much of a result is chance.
- **Replications** are kept in the file and not used: a run runs once. To see how much the numbers differ, press **New seed** and run again.

A file can hold the results of a run as a scenario. It stands in the list as "Results of" and the name, and cannot be chosen.

## Give the elements their values {#values}

Select one or more shapes. The foot of the **Simulation** pane shows the values they take:

| Value | Who takes it | Level |
|---|---|---|
| **Arrivals** | a start event: how many tokens come in | Process validation |
| **Probability** | a flow that leaves a gateway: its share of the tokens; an event on the edge of a task: how likely it is | Process validation |
| **Arrival interval** | a start event: the time from one token to the next | Time analysis |
| **Time until it happens** | an event that a token waits for, such as a timer | Time analysis |
| **Processing time** | a task: how long the work takes | Time analysis |
| **Fixed cost** | a task, for each time it is done | Resource analysis |
| **Resources needed** | a task: the people and tools that it takes while it works | Resource analysis |

Each value is one step of Undo, and Escape gives the old text back. The line under a value says where it comes from, such as this scenario or the shape. **Clear** takes the value of the scenario out again. The fold **Not used at this level** holds the values that the chosen level does not read.

With several shapes selected, the pane shows the values that all of them take, and a number you type goes to all of them. Click a flow's name under **Flows** to light it on the page.

### Times that differ {#distributions}

Work seldom takes the same time twice. Choose another kind of time in the list above the number, and each token draws its own time. Such a kind is called a **distribution**.

- **Constant**: the same time for each token.
- **Triangular**: the smallest, the most likely and the largest time. It is a good choice when you can only guess.
- **Normal**: an average, and how far most times lie from it.
- **Exponential**: only an average. It suits cases that come in by chance.
- **User distribution**: a table of values and shares. You can paste two columns into it.

Nothing is written until each number is there. The pane shows the time on average.

### Resources {#resources}

While no shape is selected, the pane lists the resources with their quantity, the fixed cost of each use and the cost for each unit of time. Press a cell, or move with the arrow keys and press Enter, and type the value. A dim value is one that nobody has set. The first two levels fold the table away.

For a task, choose **All of these** or **Any one of these**, add resources and type how many of each. **Edit List...** opens the drawing's list: see [Say who does what](topic:business-process-diagrams#who-does-what). A task with no value needs one of each resource that is **Responsible** for it.

### Values on the shapes {#rows}

Times, costs and shares can stand on the shapes as Shape Data too, where every scenario finds them. Right-click an activity or a sequence flow and choose **Data**, then **Add Simulation Rows**. A value of a scenario counts before the same value on the shape.

## What the results mean {#results}

[Results](ctl:SimulationResults) shows and hides the tables. **Processes** has a row for each process, **Elements** one for each step, and **Resources**, at the third level, one for each person or tool. **Run** gives the level, the length and the notes. Drag the top edge of the tables to make them taller.

| Column | What it says |
|---|---|
| **Tokens created** | The tokens that came into the process. |
| **Tokens started** | The tokens that came to the step. |
| **Tokens completed** | The tokens that the step or the process is done with. |
| **Reached an end event** | The tokens at an end event. More than came in means that ways side by side were not joined again. |
| **Shortest time**, **Longest time**, **Average time** | How long a token was in the step or in the process, its waits included. |
| **Total time** | For a step, the times of all its tokens added up. For a process, those of all its tasks. |
| **Waiting, shortest**, **longest** and **average** | How long tokens waited for a person or a tool. |
| **Waiting, deviation** | How much the waits differ. A large one means that some waited far longer than others. |
| **Waiting, total** | The waits of all tokens added up. |
| **Quantity** | How many there are of the person or tool. |
| **Utilization** | The share of the run in which they were busy. Near 100 %, work waits for them. |
| **Uses** | How often they were taken for work. |
| **Total fixed cost** | The fixed cost of each use, or of each time the step was done, added up. |
| **Total cost by time** | The time they were busy, multiplied by their cost for each unit of time. |
| **Total cost** | Both costs together. The last row adds them for all resources. |

An empty cell means that there is nothing to tell, which is not 0. A time reads such as 1 h 30 min. Point at it to see the exact number.

- **Notes** lists what else to know, such as tokens that still wait where ways join. Press a note about a shape to see it.
- Press a heading to sort by its column: first up, then down, then back to the order of the process.
- Click a row, or select it and press [Enter](key:Enter), to see its shape on the page. A shape that you select marks its row, and the row of a deleted shape says so.
- A step of a sub-process page that two shapes use has two rows, and each name says through which.

### Copy and export {#export}

**Copy**, [Ctrl+C](key:Cmd+C) or the menu of a row puts the rows you chose on the clipboard, or all rows, with their headings. **Export...** saves every table in a workbook (.xlsx), or the table shown as CSV or tab-separated text.

When the drawing has changed since the run, the table says so and offers **Run again**. Export then asks first, because it makes a new run. The drawing keeps no results: run it again to have them back.

With the keyboard, press [F6](key:F6) until the table has it. The arrows move from row to row, Space chooses rows, and [Esc](key:Escape) goes back to the page.

## When a run ends {#run-ends}

- With no **Duration**, a run ends when nothing is left to do. It lasts until the last thing that happened.
- With a duration, the run ends at that time, whatever has come in. A token that is still inside counts as started and not as completed.
- [Stop](ctl:SimulationStop) ends it at once.
- A run also ends after 1,000,000 tokens, 20,000,000 steps or 100 years on its clock.

A start event with an interval, no number of arrivals and no duration would never stop. The findings say so, and the run does not begin.

A token can wait for good: where ways join and one brings nothing, for a message that nobody sends, or for a resource that is not there. It does not keep the run going, and **Notes** names it.

## What a run leaves out {#not-simulated}

These shapes stop a run, and the findings name them. Draw something else in their place while you simulate:

| Not simulated | Draw instead |
|---|---|
| A task or sub-process with several instances | One task whose time covers all of them |
| An event with several triggers | An event with one trigger, or a start event for each |
| A complex gateway | An exclusive, parallel or inclusive gateway |
| An event-based gateway that starts a process | A start event for each way to begin |
| A plain task right after an event-based gateway | The event it waits for, then the task |
| A transaction or an ad hoc sub-process | A plain sub-process, its steps joined by flows |
| An event sub-process | An event on the edge of the sub-process, with a flow to those steps |

A **loop marker** does not stop a run, but the task is done once. Draw the loop with a gateway and a flow back, and give that flow its share.

Data, notes, groups and the tasks that take work back have no part in a run.

Shifts, holidays and priorities are not available yet: a resource works at every hour of the run, and a day on the clock has 24 hours. Read the clock as hours at work, and leave the nights out of your times.

## BPMN files with simulation data {#bpmn-files}

A `.bpmn` file can hold scenarios, in the form of the BPSim standard.

- **Open a file.** Its scenarios come with the model, with their times, costs and people. The card names them and says which values are left out or stay unused, such as calendars. See [Open a BPMN or XPDL process model](topic:open-process-models#bpmn).
- **Save a file.** The scenarios go into it, and the values on the shapes with them. Turn off **Simulation scenarios** on the card to leave them out. See [Save a drawing as a BPMN process model](topic:save-process-models#card).
- **Results.** The results of a run are not written to a `.bpmn` file. Use **Export...** for those.

Simulation data in an XPDL file is left out when you open it. Type the values in the pane.

## With commands {#commands}

A program, an agent or the command line runs a process too. `diacraft-cli simulate` does it in one line and prints the results: see [Run a process from the command line](topic:use-diacraft-cli#simulate).

1. `simulation.set` gives the start event its number of tokens, and each task its time.
2. `simulation.check` says whether the process can run. It names each shape that stops it or lacks a value.
3. `simulation.run` runs the process and answers with the tables.
4. `simulation.export` writes those tables to a workbook, or one table as CSV or TSV.

See also:

- [Draw business process diagrams](topic:business-process-diagrams);
- [Sub-process pages](topic:sub-process-pages);
- [Check a diagram](topic:check-diagram).
