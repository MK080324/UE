export interface ThemeColors {
  "editor.background": string;
  "editor.foreground": string;
  "editorGutter.background": string;
  "editorLineNumber.foreground": string;
  "editorLineNumber.activeForeground": string;
  "editor.selectionBackground": string;
  "editor.lineHighlightBackground": string;
  "sideBar.background": string;
  "sideBar.foreground": string;
  "sideBarSectionHeader.foreground": string;
  "statusBar.background": string;
  "statusBar.foreground": string;
  "tab.activeBackground": string;
  "tab.inactiveBackground": string;
  "tab.activeForeground": string;
  "tab.inactiveForeground": string;
  "panel.border": string;
  "input.background": string;
  "input.foreground": string;
  "input.border": string;
  "focusBorder": string;
  "button.background": string;
  "button.foreground": string;
  "scrollbarSlider.background": string;
  "scrollbarSlider.hoverBackground": string;
}

export interface TokenColors {
  keyword: string;
  string: string;
  number: string;
  comment: string;
  type: string;
  function: string;
  variable: string;
  operator: string;
  punctuation: string;
  property: string;
  constant: string;
}

export interface UETheme {
  name: string;
  displayName: string;
  type: "dark" | "light";
  colors: ThemeColors;
  tokenColors: TokenColors;
  gradients: Partial<Record<keyof TokenColors, [string, string]>>;
}
