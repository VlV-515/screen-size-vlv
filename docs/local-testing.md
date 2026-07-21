# Local Testing

Use the packaged app for real shortcut testing because macOS Accessibility permissions are granted to the app bundle.

```sh
swift build && ./scripts/package-app.sh && open /Users/vlv/Sites/SideProjects/screen-size-vlv/dist/screen-size-vlv.app
```

If shortcuts do not move the active window, open the app menu and request Accessibility access, then enable `screen-size-vlv` in System Settings.
