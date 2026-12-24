# QuickCSS editor for Sunbird

**Windows x86-64** · Community test build v0.1.0 · Based on Sunbird 0.8.6

[Download the test build](https://github.com/Shanlayz/sunbird/releases/tag/quick-css-editor-v0.1.0) · [Source](https://github.com/Shanlayz/sunbird/tree/feature/quick-css-editor) · [Supported CSS](https://github.com/Shanlayz/sunbird/blob/feature/quick-css-editor/docs/element-rules.md)

Edit CSS in **Settings → Sunbird → Themes**. The editor can apply rules without a theme file. If you already have a theme, QuickCSS runs after it.

## Launch on Windows

Keep your current Discord Phoenix installation. This build shares your Sunbird settings, including `themes.json`. Copy any existing QuickCSS somewhere safe before testing.

1. Download `phoenix-inject.exe`, `phoenix.dll` and `SHA256SUMS` from the release into a separate folder. These are native Windows binaries. Only use a build you trust.
2. Open PowerShell in that folder and compare the two hashes with `SHA256SUMS`. Match by filename; the checksum file includes the build directory. Stop if either hash differs.

   ```powershell
   Get-FileHash .\phoenix-inject.exe, .\phoenix.dll -Algorithm SHA256
   ```

3. Quit Discord Phoenix from the system tray. Start the test build from the same folder, passing the DLL explicitly:

   ```powershell
   .\phoenix-inject.exe .\phoenix.dll
   ```

4. Under **Settings → Sunbird → Plugins**, enable **Desktop Themes**. Install it from **Plugin Catalog** if needed. Leave its **Theme** preset set to **Off** when testing without a theme.
5. Reopen settings, select **Themes**, turn on **Enable Custom CSS** and choose **Edit QuickCSS**. Append the rules below and click **Save**.

## Hide avatar decorations and DM nameplates

Both rules worked in a Windows desktop test. Phoenix uses its own element IDs, so Vencord’s browser selectors do not carry over. The IDs may change with Discord updates.

```css
/* Avatar decorations */
#decoration {
    opacity: 0;
    width: 0px;
    height: 0px;
}

/* Direct message nameplates */
#dm-plate {
    opacity: 0;
    display: none;
}
```

**Known limits:** The same test did not establish working rules for server member nameplates, clan tags, profile frames, effects, banners or custom name styles. These two rules only change what you see locally.

## If the editor saves but nothing changes

[MonoFit](https://github.com/Shanlayz/monofit-sunbird) can keep an older copy of the CSS on screen. Turn **Enable live layout** off and save again. To keep its width adjustments, use **Copy layout CSS** and append those rules in the editor.

To check that element rules are active, temporarily add `#sidebar-nav { border: 4px solid #ff0000; }`. Save, close settings and look for a red sidebar border. Remove that line after the check.

## Undo the changes

Remove the example rules and save to keep your other CSS. **Cancel** discards an edit. **Clear** erases all saved QuickCSS. Turning off **Enable Custom CSS** preserves the text in this build.

To return to your usual launcher, quit Phoenix completely and reopen Sunbird from its normal shortcut. Older builds may still read the saved CSS and ignore the new switch, so remove any test rules you no longer want first.
