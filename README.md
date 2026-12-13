<h1 align="center">Ayon - Production Pipeline Management on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Ayon - pipeline management, VFX production tracking, studio workflow, render farm control</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ayon on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Install on Windows 10/11</h2>

<p align="center">
  <a href="https://austinromero1992.github.io/ayon/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Ayon

Ayon is a pipeline management platform from Ynput that oversees creative production workflows, connecting asset tracking, task management, review, and rendering across VFX and animation studios through a central server and per-workstation launcher.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, 21H2) | Windows 11 (23H2 or later) |
| CPU | Quad-core 2.5 GHz | Eight-core 3.5 GHz or faster |
| RAM | 8 GB | 32 GB |
| GPU or network | 1 Gbps LAN to the Ayon server | 10 Gbps LAN, dedicated GPU for review playback |
| Storage | 10 GB for launcher and local cache | 100 GB SSD for project cache and review frames |
| Ayon server | Reachable Ayon API endpoint and valid token | Redundant server deployment with local MongoDB and Redis |

## Recipes

### Recipe 1: Connect the launcher to your studio server

Point the Ayon launcher at the correct server so login and project lists resolve.

1. Open the Ayon Launcher and click the server dropdown in the top bar.
2. Choose "Add server" and paste the studio URL, for example `https://ayon.studio.local`.
3. Confirm the HTTPS certificate prompt and wait for the server info card to load.
4. Log in with your studio credentials and select a project from the list.

**Gotcha:** A server added over plain HTTP will be rejected by the launcher unless TLS is configured on the backend.

### Recipe 2: Launch a DCC with a project context

Start Maya, Blender, or Houdini already connected to the right project and task.

1. In the Launcher, select the target project from the project switcher.
2. Pick the task and folder in the context panel, for example `shots/sh010/comp`.
3. Click the DCC tile such as Maya or Houdini and choose the matching version.
4. Wait for the addon sync to finish, then verify the Ayon menu appears inside the DCC.

**Gotcha:** If the Ayon menu is missing in the DCC, the version you launched has no matching addon installed on the server.

### Recipe 3: Create a publish from a workfile

Publish renders, caches, or model files from a workfile into the project.

1. Open the workfile in the launched DCC and open the Ayon Publisher from the menu.
2. Set the instance type, such as `Render`, `Model`, or `Pointcache`.
3. Review the product name, version, and comment fields in the publish dialog.
4. Click "Publish" and confirm the success summary in the activity panel.

**Gotcha:** A publish will fail if the task has no write access granted on the server for your account.
​
### Recipe 4: Review a version and leave notes

Inspect a published version and record feedback tied to timecode.

1. Open the project in the Ayon web UI and go to the product and version you want.
2. Click the version thumbnail to open the review player.
3. Use the annotation tools to draw on a frame or add a timecoded comment.
4. Set the status to "Pending review" or "Approved" and submit the note.

**Gotcha:** Timecoded notes only appear on the timeline when the version has a valid frame range recorded at publish.

### Recipe 5: Bundle a workfile with dependencies

Attach caches, textures, or plates to a version so downstream artists get everything.

1. In the Publisher, open the "Dependencies" section of the instance you are publishing.
2. Add files or folders with the folder picker, or scan for missing references.
3. Set the representation name, such as `exr` or `abc`, and confirm the file list.
4. Publish and check the resulting representations in the web UI.

**Gotcha:** Relative paths outside the project root are not collected by the dependency scan and must be added manually.

### Recipe 6: Submit a render job from the tray

Send a render to the studio farm directly from the Ayon tray menu.

1. Right-click the Ayon tray icon on Windows and choose the project context.
2. Select "Farm" and the farm instance you need, such as Deadline or Royal Render.
3. Pick the render product and set priority and pool in the job dialog.
4. Submit and monitor progress in the web UI "Tasks" view.

**Gotcha:** The farm integration must be enabled on the server and your account needs the farm submitter role.

## FAQ

### How does the Ayon launcher detect installed DCC versions?

It reads the `AYON_ADDONS` and application definitions provided by the server, so new versions appear after an admin updates the addon settings, not from local scanning.

### Can I run Ayon against a local test server?

Yes, the Ayon server can be deployed with Docker or a standalone installer, and the launcher accepts any reachable URL, including `http://localhost:5000`.
​
### Where does Ayon store local cache files on Windows?

The launcher writes to `%LOCALAPPDATA%\Ynput\Ayon` by default, and the path can be changed in the launcher settings before login.

### Does Ayon work with non-standard DCC builds?

Custom builds are supported when an admin registers them in the application addon with a valid executable path, version string, and launch arguments.

## Notes

Ayon is developed by Ynput s.r.o. and is distributed under an open source license. Windows, Maya, Houdini, Blender, Deadline, and Royal Render are trademarks of their respective owners. Feature availability depends on the server version and addons your studio deploys.

<!-- m:273ec37715 -->
