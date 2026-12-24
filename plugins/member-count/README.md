# Member Count (Stacked)

See the online count and total membership on two separate lines in each server tooltip. The stacked layout gives larger numbers more room, especially with monospace fonts.

[Download v1.3.0](https://github.com/Shanlayz/sunbird/releases/tag/member-count-stacked-v1.3.0) · [Preview](#preview) · [More Sunbird projects](https://github.com/Shanlayz/sunbird#projects-by-shanlayz)

## Install

1. Disable the bundled **Member Count** plugin first. Both versions use the `member-count` identifier.
2. Open **Settings → Sunbird → Plugins → + URL**.
3. Paste:

   ```text
   https://raw.githubusercontent.com/Shanlayz/sunbird/member-count-stacked-v1.3.0/plugins/member-count/dist/member-count.wasm
   ```

4. Enable **Member Count**, check that the version is **1.3.0**, then hover over a server icon.

You can also download `member-count.wasm` from the release and install it through **+ File**.

## Behavior

- Online count appears on the first row with a green indicator.
- The second row shows the total next to a group icon.
- Labels use muted text while counts retain their accent and foreground colors, producing rows such as `48,402 online` and `158,927 members`.
- Number grouping still follows the account language.
- Counts still refresh using the original plugin's five-minute cache and paginated guild requests.
- No theme or CSS changes are needed.

## Preview

![Server tooltip showing online and total counts on separate rows](https://raw.githubusercontent.com/Shanlayz/sunbird/7759c24fe174a8b08471675e5e2734d8452f23f2/docs/member-count-stacked.png)

## Verification

Sunbird's plugin harness passes all four member-count scenarios:

- Online and total counts render as separate rows.
- Number grouping follows language.
- Region-independent language grouping works.
- The five-minute cached count remains intact.

The component also passes Clippy with warnings denied. Live tooltip appearance should still be checked against your current Phoenix build.

## Attribution and license

Based on Sunbird's **Member Count** plugin by **acasamit**. Stacked layout by **Shanlayz**.

Licensed under **EUPL-1.2**, matching the upstream project.
