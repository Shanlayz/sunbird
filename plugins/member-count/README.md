# Member Count (Stacked)

A variant of Sunbird's **Member Count** plugin that places the online count and total member count on **separate rows** in server tooltips. This prevents long six-digit counts from overflowing the tooltip border.

## Install

1. Disable the bundled **Member Count** plugin first. Running both versions would show duplicate counts.
2. Open **Settings → Sunbird → Plugins → + URL**.
3. Paste:

   ```text
   https://raw.githubusercontent.com/Shanlayz/sunbird/member-count-stacked-v1.3.0/plugins/member-count/dist/member-count.wasm
   ```

4. Enable **Member Count** and reopen a server tooltip.

You can also download `member-count.wasm` from the release and install it through **+ File**.

## Behavior

- Online count appears on the first row with a green indicator.
- Total member count appears on the second row with a proper members icon.
- Labels use muted text while counts retain their accent and foreground colors, producing rows such as `48,402 online` and `158,927 members`.
- Number grouping still follows the account language.
- Counts still refresh using the original plugin's five-minute cache and paginated guild requests.
- No theme or CSS changes are needed.

## Preview

![Modern stacked member-count preview](../../docs/member-count-modern.svg)

![Member-count overflow fix comparison](../../docs/member-count-overflow-fix.svg)

Both graphics are illustrations using fictional counts, not account screenshots.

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
