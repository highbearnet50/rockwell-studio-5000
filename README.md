<h1 align="center">Rockwell Studio 5000 - PLC Programming Environment on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Rockwell Studio 5000 - ladder logic, tag database, controller emulation, project versioning</i></p>

<p align="center"><img src="./assets/cover.png" alt="Rockwell Studio 5000 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://highbearnet50.github.io/rockwell-studio-5000/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Rockwell Studio 5000

Rockwell Studio 5000 is Rockwell Automation's Windows desktop environment for programming Logix family controllers. Engineers author ladder logic and structured text, manage controller-scoped tag databases, run emulated controllers, and version project files across a plant's control system lifecycle.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core |
| RAM | 8 GB | 16 GB or more |
| Network | 100 Mbps Ethernet adapter | 1 Gbps Ethernet, isolated control VLAN |
| Storage | 40 GB free on system drive | 100 GB SSD, separate drive for project archives |
| Controller firmware | Logix firmware v20.011 | Logix firmware v32 or later for Ladder and FBD |

## Recipes

### Recipe 1: Create a new controller project and set the controller type

Start a project tied to the exact processor you will download to.

1. Launch Studio 5000 and choose New Project.
2. In the New Project dialog, select the controller model and firmware revision from the dropdowns.
3. Name the project and confirm the file location, then click Next.
4. Add a program and routine if prompted, then click Finish.

**Gotcha:** The firmware revision you pick at creation cannot be raised later without an upgrade step, so confirm the controller nameplate revision first.

### Recipe 2: Author a rung of ladder logic with XIC and OTL instructions

Build a simple seal-in rung and verify it compiles.

1. Open the MainRoutine under the Tasks folder in the Controller Organizer.
2. Drag an XIC instruction onto the rung and assign a tag to its operand field.
3. Insert an OTL instruction to the right and assign the output tag.
4. Click the Verify toolbar button or press F7 to compile the routine.

**Gotcha:** Unassigned operand fields show as `?` and block verification, so fill every tag box before compiling.

### Recipe 3: Create a controller-scoped tag in the tag database
​
Add a new BOOL tag that all programs can see.

1. Double-click Controller Tags in the Controller Organizer.
2. Switch to the Edit Tags tab and click the last empty row.
3. Type the tag name, set the data type to BOOL, and press Enter.
4. Save the project with Ctrl+S so the tag persists.

**Gotcha:** Tags created inside a program's Program Tags are local only, so check the scope column before referencing a tag from another program.

### Recipe 4: Add a new routine and schedule it in the task

Attach a periodic routine so it runs on its own schedule.

1. Right-click the Tasks folder and choose New Task, then set the task type to Periodic.
2. Set the period and priority, then click OK.
3. Right-click the new task and choose New Routine, then pick Ladder Diagram.
4. Open the task's schedule and confirm the routine is listed as scheduled.
​
**Gotcha:** An unscheduled routine never executes even when enabled, so verify the schedule tab after adding the routine.

### Recipe 5: Verify and download the project to an emulated controller

Test logic in emulation before touching real hardware.

1. Open the Communications menu and choose Who Active.
2. Browse to the emulator instance and select it, then click Set Project Path.
3. Click the Download toolbar button and confirm the dialog that warns of a controller keying change.
4. Put the emulator in Run mode and watch the rung states in the ladder view.

**Gotcha:** The emulator must be launched and running before Who Active will list it, so start it first.

### Recipe 6: Save a project archive as an ACD file for versioning

Export the full project as a single archival file.

1. Open the File menu and choose Save As.
2. Change the file type dropdown to ACD (Studio 5000 Project).
3. Name the file with a revision suffix such as `Line3_Rev12.ACD` and choose the archive folder.
4. Click Save, then confirm the file appears in the target directory.

**Gotcha:** Open ACD files lock the path until closed, so close the project in Studio 5000 before copying or renaming the archive.

## FAQ

### Can I open an older RSLogix 5000 project in Studio 5000?

Yes. Studio 5000 opens legacy RSLogix 5000 project files and prompts you to save a converted copy. The original stays untouched, so keep the legacy file as a rollback point.

### How do I move a project between two controllers of different firmware revisions?

Use the Change Controller dialog under the Logic menu to retarget the project to the new controller model and revision. Each upgrade step rewrites the project file, so archive a copy first.

### Where does Studio 5000 store its default project directory?

The install sets a default working folder under your Windows user profile, viewable in Tools and Options under the Project tab. Point it at a version-controlled network share to keep archives centralized.

### Can I run a controller emulator without a physical PLC on the network?

Yes. The bundled emulator runs as a software controller that Studio 5000 reaches through Who Active like real hardware. It requires a valid activation and sufficient RAM for the emulated processor.

## Notes

Rockwell Studio 5000 and RSLogix 5000 are trademarks of Rockwell Automation, Inc. Product names and firmware revisions referenced here belong to their respective owners. Screens, menus, and dialog labels may differ between Studio 5000 releases.

<!-- m:fd28497f3a -->

