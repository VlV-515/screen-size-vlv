# Local Testing

Use the packaged app to test shortcuts: macOS grants Accessibility permission to the app bundle.

1. Quit any installed copy. Both versions use the same shortcuts and preferences.
2. Package and open the app:

   ```sh
   ./scripts/package-app.sh && open 'dist/Screen size vlv.app'
   ```

3. Allow Accessibility access. The ad-hoc signature changes with every build, so macOS may ask again. If the switch is already on and windows do not move, remove the app from the list in System Settings and add it back.

Check the four actions, the overlay, recording a shortcut that is already in use, and opening the app again with the menu bar icon hidden.

To review only the interface, run `npm run dev` and open the address it prints. The answers are fictional.
