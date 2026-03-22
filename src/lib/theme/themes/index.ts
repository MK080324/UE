import type { UETheme } from "../types";

const catppuccin: UETheme = {
  name: "catppuccin-mocha", displayName: "Catppuccin Mocha", type: "dark",
  colors: {
    "editor.background": "#1e1e2e", "editor.foreground": "#cdd6f4",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#6c7086",
    "editorLineNumber.activeForeground": "#cdd6f4", "editor.selectionBackground": "#45475a",
    "editor.lineHighlightBackground": "#1e1e2e20", "sideBar.background": "#181825",
    "sideBar.foreground": "#cdd6f4", "sideBarSectionHeader.foreground": "#6c7086",
    "statusBar.background": "#181825", "statusBar.foreground": "#6c7086",
    "tab.activeBackground": "#1e1e2e", "tab.inactiveBackground": "#181825",
    "tab.activeForeground": "#cdd6f4", "tab.inactiveForeground": "#6c7086",
    "panel.border": "#313244", "input.background": "#313244", "input.foreground": "#cdd6f4",
    "input.border": "#45475a", "focusBorder": "#89b4fa", "button.background": "#89b4fa",
    "button.foreground": "#1e1e2e", "scrollbarSlider.background": "#585b70",
    "scrollbarSlider.hoverBackground": "#6c7086",
  },
  tokenColors: {
    keyword: "#cba6f7", string: "#a6e3a1", number: "#fab387", comment: "#6c7086",
    type: "#f9e2af", function: "#89b4fa", variable: "#cdd6f4", operator: "#89dceb",
    punctuation: "#9399b2", property: "#74c7ec", constant: "#fab387",
  },
  gradients: {
    keyword: ["#cba6f7", "#f38ba8"], string: ["#a6e3a1", "#94e2d5"],
    function: ["#89b4fa", "#74c7ec"], type: ["#f9e2af", "#fab387"],
    number: ["#fab387", "#f38ba8"], property: ["#74c7ec", "#89dceb"],
  },
};

const dracula: UETheme = {
  name: "dracula", displayName: "Dracula", type: "dark",
  colors: {
    "editor.background": "#282a36", "editor.foreground": "#f8f8f2",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#6272a4",
    "editorLineNumber.activeForeground": "#f8f8f2", "editor.selectionBackground": "#44475a",
    "editor.lineHighlightBackground": "#44475a40", "sideBar.background": "#21222c",
    "sideBar.foreground": "#f8f8f2", "sideBarSectionHeader.foreground": "#6272a4",
    "statusBar.background": "#21222c", "statusBar.foreground": "#6272a4",
    "tab.activeBackground": "#282a36", "tab.inactiveBackground": "#21222c",
    "tab.activeForeground": "#f8f8f2", "tab.inactiveForeground": "#6272a4",
    "panel.border": "#44475a", "input.background": "#44475a", "input.foreground": "#f8f8f2",
    "input.border": "#6272a4", "focusBorder": "#bd93f9", "button.background": "#bd93f9",
    "button.foreground": "#282a36", "scrollbarSlider.background": "#44475a",
    "scrollbarSlider.hoverBackground": "#6272a4",
  },
  tokenColors: {
    keyword: "#ff79c6", string: "#f1fa8c", number: "#bd93f9", comment: "#6272a4",
    type: "#8be9fd", function: "#50fa7b", variable: "#f8f8f2", operator: "#ff79c6",
    punctuation: "#f8f8f2", property: "#66d9ef", constant: "#bd93f9",
  },
  gradients: {
    keyword: ["#ff79c6", "#bd93f9"], string: ["#f1fa8c", "#50fa7b"],
    function: ["#50fa7b", "#8be9fd"], type: ["#8be9fd", "#bd93f9"],
    number: ["#bd93f9", "#ff79c6"], property: ["#66d9ef", "#50fa7b"],
  },
};

const nord: UETheme = {
  name: "nord", displayName: "Nord", type: "dark",
  colors: {
    "editor.background": "#2e3440", "editor.foreground": "#d8dee9",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#4c566a",
    "editorLineNumber.activeForeground": "#d8dee9", "editor.selectionBackground": "#434c5e",
    "editor.lineHighlightBackground": "#3b425240", "sideBar.background": "#2e3440",
    "sideBar.foreground": "#d8dee9", "sideBarSectionHeader.foreground": "#4c566a",
    "statusBar.background": "#3b4252", "statusBar.foreground": "#4c566a",
    "tab.activeBackground": "#2e3440", "tab.inactiveBackground": "#3b4252",
    "tab.activeForeground": "#d8dee9", "tab.inactiveForeground": "#4c566a",
    "panel.border": "#3b4252", "input.background": "#3b4252", "input.foreground": "#d8dee9",
    "input.border": "#4c566a", "focusBorder": "#88c0d0", "button.background": "#88c0d0",
    "button.foreground": "#2e3440", "scrollbarSlider.background": "#4c566a",
    "scrollbarSlider.hoverBackground": "#616e88",
  },
  tokenColors: {
    keyword: "#81a1c1", string: "#a3be8c", number: "#b48ead", comment: "#616e88",
    type: "#8fbcbb", function: "#88c0d0", variable: "#d8dee9", operator: "#81a1c1",
    punctuation: "#d8dee9", property: "#88c0d0", constant: "#b48ead",
  },
  gradients: {
    keyword: ["#81a1c1", "#5e81ac"], string: ["#a3be8c", "#8fbcbb"],
    function: ["#88c0d0", "#81a1c1"], type: ["#8fbcbb", "#88c0d0"],
  },
};

const tokyoNight: UETheme = {
  name: "tokyo-night", displayName: "Tokyo Night", type: "dark",
  colors: {
    "editor.background": "#1a1b26", "editor.foreground": "#a9b1d6",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#3b4261",
    "editorLineNumber.activeForeground": "#a9b1d6", "editor.selectionBackground": "#283457",
    "editor.lineHighlightBackground": "#292e4240", "sideBar.background": "#16161e",
    "sideBar.foreground": "#a9b1d6", "sideBarSectionHeader.foreground": "#565f89",
    "statusBar.background": "#16161e", "statusBar.foreground": "#565f89",
    "tab.activeBackground": "#1a1b26", "tab.inactiveBackground": "#16161e",
    "tab.activeForeground": "#a9b1d6", "tab.inactiveForeground": "#565f89",
    "panel.border": "#292e42", "input.background": "#292e42", "input.foreground": "#a9b1d6",
    "input.border": "#3b4261", "focusBorder": "#7aa2f7", "button.background": "#7aa2f7",
    "button.foreground": "#1a1b26", "scrollbarSlider.background": "#3b4261",
    "scrollbarSlider.hoverBackground": "#565f89",
  },
  tokenColors: {
    keyword: "#9d7cd8", string: "#9ece6a", number: "#ff9e64", comment: "#565f89",
    type: "#2ac3de", function: "#7aa2f7", variable: "#c0caf5", operator: "#89ddff",
    punctuation: "#9abdf5", property: "#73daca", constant: "#ff9e64",
  },
  gradients: {
    keyword: ["#9d7cd8", "#7aa2f7"], string: ["#9ece6a", "#73daca"],
    function: ["#7aa2f7", "#2ac3de"], type: ["#2ac3de", "#73daca"],
    number: ["#ff9e64", "#f7768e"], property: ["#73daca", "#9ece6a"],
  },
};

const gruvbox: UETheme = {
  name: "gruvbox-dark", displayName: "Gruvbox Dark", type: "dark",
  colors: {
    "editor.background": "#282828", "editor.foreground": "#ebdbb2",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#665c54",
    "editorLineNumber.activeForeground": "#ebdbb2", "editor.selectionBackground": "#504945",
    "editor.lineHighlightBackground": "#3c383640", "sideBar.background": "#1d2021",
    "sideBar.foreground": "#ebdbb2", "sideBarSectionHeader.foreground": "#928374",
    "statusBar.background": "#1d2021", "statusBar.foreground": "#928374",
    "tab.activeBackground": "#282828", "tab.inactiveBackground": "#1d2021",
    "tab.activeForeground": "#ebdbb2", "tab.inactiveForeground": "#928374",
    "panel.border": "#3c3836", "input.background": "#3c3836", "input.foreground": "#ebdbb2",
    "input.border": "#504945", "focusBorder": "#83a598", "button.background": "#83a598",
    "button.foreground": "#282828", "scrollbarSlider.background": "#504945",
    "scrollbarSlider.hoverBackground": "#665c54",
  },
  tokenColors: {
    keyword: "#fb4934", string: "#b8bb26", number: "#d3869b", comment: "#928374",
    type: "#fabd2f", function: "#83a598", variable: "#ebdbb2", operator: "#fe8019",
    punctuation: "#a89984", property: "#8ec07c", constant: "#d3869b",
  },
  gradients: {
    keyword: ["#fb4934", "#fe8019"], string: ["#b8bb26", "#8ec07c"],
    function: ["#83a598", "#8ec07c"], type: ["#fabd2f", "#fe8019"],
  },
};

const solarized: UETheme = {
  name: "solarized-dark", displayName: "Solarized Dark", type: "dark",
  colors: {
    "editor.background": "#002b36", "editor.foreground": "#839496",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#586e75",
    "editorLineNumber.activeForeground": "#93a1a1", "editor.selectionBackground": "#073642",
    "editor.lineHighlightBackground": "#07364240", "sideBar.background": "#073642",
    "sideBar.foreground": "#839496", "sideBarSectionHeader.foreground": "#586e75",
    "statusBar.background": "#073642", "statusBar.foreground": "#586e75",
    "tab.activeBackground": "#002b36", "tab.inactiveBackground": "#073642",
    "tab.activeForeground": "#93a1a1", "tab.inactiveForeground": "#586e75",
    "panel.border": "#073642", "input.background": "#073642", "input.foreground": "#839496",
    "input.border": "#586e75", "focusBorder": "#268bd2", "button.background": "#268bd2",
    "button.foreground": "#fdf6e3", "scrollbarSlider.background": "#586e75",
    "scrollbarSlider.hoverBackground": "#657b83",
  },
  tokenColors: {
    keyword: "#859900", string: "#2aa198", number: "#d33682", comment: "#586e75",
    type: "#b58900", function: "#268bd2", variable: "#839496", operator: "#859900",
    punctuation: "#93a1a1", property: "#268bd2", constant: "#cb4b16",
  },
  gradients: {
    keyword: ["#859900", "#2aa198"], string: ["#2aa198", "#268bd2"],
    function: ["#268bd2", "#6c71c4"], type: ["#b58900", "#cb4b16"],
  },
};

const oneDark: UETheme = {
  name: "one-dark", displayName: "One Dark", type: "dark",
  colors: {
    "editor.background": "#282c34", "editor.foreground": "#abb2bf",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#4b5263",
    "editorLineNumber.activeForeground": "#abb2bf", "editor.selectionBackground": "#3e4451",
    "editor.lineHighlightBackground": "#2c313c", "sideBar.background": "#21252b",
    "sideBar.foreground": "#abb2bf", "sideBarSectionHeader.foreground": "#636d83",
    "statusBar.background": "#21252b", "statusBar.foreground": "#636d83",
    "tab.activeBackground": "#282c34", "tab.inactiveBackground": "#21252b",
    "tab.activeForeground": "#abb2bf", "tab.inactiveForeground": "#636d83",
    "panel.border": "#3e4451", "input.background": "#3e4451", "input.foreground": "#abb2bf",
    "input.border": "#4b5263", "focusBorder": "#61afef", "button.background": "#61afef",
    "button.foreground": "#282c34", "scrollbarSlider.background": "#4b5263",
    "scrollbarSlider.hoverBackground": "#636d83",
  },
  tokenColors: {
    keyword: "#c678dd", string: "#98c379", number: "#d19a66", comment: "#5c6370",
    type: "#e5c07b", function: "#61afef", variable: "#abb2bf", operator: "#56b6c2",
    punctuation: "#abb2bf", property: "#e06c75", constant: "#d19a66",
  },
  gradients: {
    keyword: ["#c678dd", "#e06c75"], string: ["#98c379", "#56b6c2"],
    function: ["#61afef", "#56b6c2"], type: ["#e5c07b", "#d19a66"],
    number: ["#d19a66", "#e06c75"], property: ["#e06c75", "#c678dd"],
  },
};

const monokai: UETheme = {
  name: "monokai", displayName: "Monokai", type: "dark",
  colors: {
    "editor.background": "#272822", "editor.foreground": "#f8f8f2",
    "editorGutter.background": "transparent", "editorLineNumber.foreground": "#90908a",
    "editorLineNumber.activeForeground": "#f8f8f2", "editor.selectionBackground": "#49483e",
    "editor.lineHighlightBackground": "#3e3d3240", "sideBar.background": "#1e1f1c",
    "sideBar.foreground": "#f8f8f2", "sideBarSectionHeader.foreground": "#75715e",
    "statusBar.background": "#1e1f1c", "statusBar.foreground": "#75715e",
    "tab.activeBackground": "#272822", "tab.inactiveBackground": "#1e1f1c",
    "tab.activeForeground": "#f8f8f2", "tab.inactiveForeground": "#75715e",
    "panel.border": "#3e3d32", "input.background": "#3e3d32", "input.foreground": "#f8f8f2",
    "input.border": "#49483e", "focusBorder": "#a6e22e", "button.background": "#a6e22e",
    "button.foreground": "#272822", "scrollbarSlider.background": "#49483e",
    "scrollbarSlider.hoverBackground": "#75715e",
  },
  tokenColors: {
    keyword: "#f92672", string: "#e6db74", number: "#ae81ff", comment: "#75715e",
    type: "#a6e22e", function: "#66d9ef", variable: "#f8f8f2", operator: "#f92672",
    punctuation: "#f8f8f2", property: "#a6e22e", constant: "#ae81ff",
  },
  gradients: {
    keyword: ["#f92672", "#ae81ff"], string: ["#e6db74", "#a6e22e"],
    function: ["#66d9ef", "#a6e22e"], type: ["#a6e22e", "#e6db74"],
    number: ["#ae81ff", "#66d9ef"], property: ["#a6e22e", "#66d9ef"],
  },
};

export const builtinThemes: Record<string, UETheme> = {
  "catppuccin-mocha": catppuccin,
  "dracula": dracula,
  "nord": nord,
  "tokyo-night": tokyoNight,
  "gruvbox-dark": gruvbox,
  "solarized-dark": solarized,
  "one-dark": oneDark,
  "monokai": monokai,
};

export const themeList = Object.values(builtinThemes).map((t) => ({
  name: t.name,
  displayName: t.displayName,
}));
