import { Compartment, StateEffect } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { tags } from "@lezer/highlight";
import type { Extension } from "@codemirror/state";
import type { UETheme } from "./types";
import { builtinThemes } from "./themes/index";

let currentTheme: UETheme = builtinThemes["catppuccin-mocha"];
let styleEl: HTMLStyleElement | null = null;

const cmThemeCompartment = new Compartment();
const cmHighlightCompartment = new Compartment();

const activeViews = new Set<EditorView>();

/** Dispatched when the theme changes, so ViewPlugins can rebuild. */
export const themeChanged = StateEffect.define<null>();

function setCSSVariables(theme: UETheme): void {
  const root = document.documentElement;
  for (const [key, value] of Object.entries(theme.colors)) {
    root.style.setProperty(`--ue-${key.replace(/\./g, "-")}`, value);
  }
  for (const [key, value] of Object.entries(theme.tokenColors)) {
    root.style.setProperty(`--ue-tok-${key}`, value as string);
  }
  for (const [key, colors] of Object.entries(theme.gradients)) {
    if (colors) {
      root.style.setProperty(`--ue-grad-${key}-start`, colors[0]);
      root.style.setProperty(`--ue-grad-${key}-end`, colors[1]);
    }
  }
}

function buildTokenCSS(): string {
  const classMap: Record<string, string> = {
    keyword: "tok-keyword",
    string: "tok-string",
    number: "tok-number",
    comment: "tok-comment",
    type: "tok-typeName",
    function: "tok-function",
    variable: "tok-variableName",
    operator: "tok-operator",
    punctuation: "tok-punctuation",
    property: "tok-propertyName",
    constant: "tok-constant",
  };

  let css = "";
  for (const [type, cls] of Object.entries(classMap)) {
    css += `.cm-editor .${cls} { color: var(--ue-tok-${type}); }\n`;
  }
  css += `.cm-editor .tok-comment { font-style: italic; }\n`;

  for (const type of Object.keys(classMap)) {
    css += `.cm-editor .ue-grad-${type} {
  background: linear-gradient(90deg, var(--ue-grad-${type}-start, var(--ue-tok-${type})), var(--ue-grad-${type}-end, var(--ue-tok-${type})));
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
  color: transparent;
}\n`;
  }
  return css;
}

function injectTokenStyles(): void {
  if (!styleEl) {
    styleEl = document.createElement("style");
    styleEl.id = "ue-theme-tokens";
    document.head.appendChild(styleEl);
  }
  styleEl.textContent = buildTokenCSS();
}

function buildCMTheme(theme: UETheme): Extension {
  return EditorView.theme(
    {
      "&": {
        backgroundColor: theme.colors["editor.background"],
        color: theme.colors["editor.foreground"],
      },
      ".cm-gutters": {
        backgroundColor: theme.colors["editorGutter.background"],
        color: theme.colors["editorLineNumber.foreground"],
        border: "none",
      },
      ".cm-activeLineGutter": {
        color: theme.colors["editorLineNumber.activeForeground"],
        backgroundColor: "transparent",
      },
      "&.cm-focused .cm-selectionBackground, .cm-selectionBackground": {
        backgroundColor: `${theme.colors["editor.selectionBackground"]} !important`,
      },
      ".cm-activeLine": {
        backgroundColor: theme.colors["editor.lineHighlightBackground"],
      },
      ".cm-cursor, .cm-dropCursor": {
        borderLeftColor: theme.colors["editor.foreground"],
      },
    },
    { dark: theme.type === "dark" },
  );
}

function buildHighlightStyle(theme: UETheme): HighlightStyle {
  return HighlightStyle.define([
    { tag: tags.keyword, color: theme.tokenColors.keyword },
    { tag: tags.string, color: theme.tokenColors.string },
    {
      tag: [tags.number, tags.integer, tags.float],
      color: theme.tokenColors.number,
    },
    {
      tag: [tags.lineComment, tags.blockComment, tags.comment],
      color: theme.tokenColors.comment,
      fontStyle: "italic",
    },
    { tag: tags.typeName, color: theme.tokenColors.type },
    {
      tag: [
        tags.function(tags.variableName),
        tags.function(tags.propertyName),
      ],
      color: theme.tokenColors.function,
    },
    { tag: tags.variableName, color: theme.tokenColors.variable },
    { tag: tags.operator, color: theme.tokenColors.operator },
    {
      tag: [tags.punctuation, tags.bracket, tags.separator],
      color: theme.tokenColors.punctuation,
    },
    { tag: tags.propertyName, color: theme.tokenColors.property },
    {
      tag: [tags.bool, tags.null, tags.atom],
      color: theme.tokenColors.constant,
    },
  ]);
}

export function initTheme(themeName?: string): void {
  const name = themeName ?? "catppuccin-mocha";
  currentTheme = builtinThemes[name] ?? builtinThemes["catppuccin-mocha"];
  setCSSVariables(currentTheme);
  injectTokenStyles();
}

export function getThemeExtensions(): Extension[] {
  return [
    cmThemeCompartment.of(buildCMTheme(currentTheme)),
    cmHighlightCompartment.of(
      syntaxHighlighting(buildHighlightStyle(currentTheme), {
        fallback: true,
      }),
    ),
  ];
}

export function registerView(view: EditorView): void {
  activeViews.add(view);
}

export function unregisterView(view: EditorView): void {
  activeViews.delete(view);
}

export function switchTheme(name: string): void {
  const theme = builtinThemes[name];
  if (!theme) return;
  currentTheme = theme;
  setCSSVariables(theme);

  const cmTheme = buildCMTheme(theme);
  const highlight = syntaxHighlighting(buildHighlightStyle(theme), {
    fallback: true,
  });

  for (const view of activeViews) {
    view.dispatch({
      effects: [
        cmThemeCompartment.reconfigure(cmTheme),
        cmHighlightCompartment.reconfigure(highlight),
        themeChanged.of(null),
      ],
    });
  }
}

export function getCurrentTheme(): UETheme {
  return currentTheme;
}

export function getThemeName(): string {
  return currentTheme.name;
}
