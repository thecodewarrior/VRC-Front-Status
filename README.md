<div align="center">
  <h1>VRC Front Status</h1>
  <p>A simple solution for plural folks to indicate alter front status through the in-game chatbox</p>
  <img src="./readme_example.png" alt="icon">
</div>

## Usage

### Downloading

Download the latest release for your platform from
the [GitHub releases](https://github.com/thecodewarrior/VRC-Front-Status/releases) and move it somewhere memorable

### Configuring

After opening the application, entering Edit Mode will present you with a text input. 
- Write each status on a separate line.
- Multi-line statuses can be specified using `\n`
- Headers or separators can be specified `#` at the start of a line. 
The app also includes formatting instructions in the UI, so you won't need to refer back to these docs in everyday usage.

### Usage

Open the application. While in VRChat, open the steam desktop overlay and click one of the status selector buttons. Your
chatbox should now be set to that status text. Selecting `(none)` will clear the chatbox and return control to you,
allowing you to use the chatbox normally. If you find the buttons hard to click from within the overlay, you can adjust
their size in Edit Mode.

### Auto-Launch with VRCX

1. Open the main VRCX window
2. Click `Manage > Settings` in the bottom-left corner
3. Go to the `Advanced` tab and scroll down to the `App Launcher` section
4. Click the `Auto-Launch Folder` button to open the folder in explorer
5. Drag the exe into the folder, holding `Alt` while dropping it to create a link.

## Advanced Usage

### Driving an Avatar Parameter

If you have a custom avatar, you can integrate it with the application, allowing your avatar to react to status changes.
1. Create an integer animator parameter on your avatar
2. Open the application and put your parameter name in the `Status parameter` field
3. Add the value to set at the end of each status (e.g. `f: Jane = 5` will set your parameter to `5` when selected)
   - This value defaults to `0` if not specified
   - Disabling the status using the `(none)` toggle will reset the value to `0`
4. Make your avatar react to the changes!
