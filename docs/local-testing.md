# Local Testing

Use the packaged app to test shortcuts: macOS grants Accessibility permission to the app bundle.

1. Quit any installed copy. Both versions use the same shortcuts and preferences.
2. Package and open the app:

   ```sh
   ./scripts/package-app.sh && open 'dist/Screen size vlv.app'
   ```

3. Allow Accessibility access. With the [local certificate](release.md#signing-policy) the permission stays between builds. Changing from a build without it asks one last time: if the switch is already on and windows do not move, remove the app from the list in System Settings and add it back. Without the certificate, that happens after every build.

Check the four actions, the overlay, recording a shortcut that is already in use, and opening the app again with the menu bar icon hidden. While Preferences is open there are two processes; closing the window must leave only the background one.

To review only the interface, run `npm run dev` and open the address it prints. The answers are fictional. Add `?update` to pretend that there is a new version, or `?update=fail` for one with a wrong signature. `npm run tauri dev` opens the real Preferences window alone, without shortcuts or menu bar icon.
