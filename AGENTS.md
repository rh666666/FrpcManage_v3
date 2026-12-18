# AGENTS.md

This file records working conventions, mandatory constraints, and design direction. Implementation details belong in the code. Read the relevant code, scripts, and configuration before making changes.

## Working style

- Change only the files required for the task. Do not touch unrelated changes already in the working tree.
- Follow the existing toolchain, stack, and implementation patterns. Do not introduce a parallel approach.
- Update [README.md](README.md) when user-visible behavior changes.
- Run the relevant checks when finished and fix any failures. Never claim something is verified without verifying it.

## Commands

- Install dependencies: `pnpm install`
- Start the full app: `pnpm tauri dev` (port `1420` must be free)
- Type-check and build the frontend: `pnpm build`
- Build the release binary: `pnpm tauri build --no-bundle`
- Run Rust tests from `src-tauri`: `cargo test`

## Implementation rules

- Use pnpm as the only package manager.
- Use Preact on the frontend. Import hooks from `preact/hooks`; do not introduce React.
- Use Simplified Chinese for user-facing copy. Do not add an i18n framework.
- Use the shared `Icon` component for every icon. Do not use emoji or decorative Unicode as icons.
- Do not call Tauri APIs directly from components. Register, wrap, and grant permissions for new IPC as existing code does.
- Use only `var(--*)` theme variables for colors. Do not hard-code raw colors.
- When adding a theme, wire up its variables, types, and theme option. Do not update only one place.
- When changing the tray menu, keep mouse and keyboard on the same action list in the same order.

## UI rules

- Keep the interface restrained and low-decoration. Build hierarchy with type size, weight, and whitespace.
- Do not build a traffic dashboard or generic AI-style UI. Avoid gradients, rainbow navigation, nested rounded cards, glass effects, and heavy shadows.
- Use a neutral background for selected states, not an accent fill. Reserve the accent for primary buttons and focus indicators.
- Use status colors only for status, validation, and danger actions. Use the accent for active switches, not green.
- Put page-level actions in the toolbar of their own pane. Do not put them in the page header.
- Show row actions on hover; they may stay visible on the selected row. Use one product sentence plus one action for empty states.
- Keep unwired actions `disabled` and explain why in `title`.
- Support Esc and overlay-click dismissal for modals. Right-align footer buttons, with Cancel before the confirm action.
- Show common server fields directly in the config editor. Collapse advanced groups by default.
- Place the proxy/visitor inspector below its group. Do not use per-field dialogs.
- Saving is document-level. `Ctrl+S` and the Save button are equivalent; Refresh comes before Save.
- Do not fire keyboard shortcuts while an input control has focus. Put shortcut hints in `title`; do not add a `Kbd` component.
