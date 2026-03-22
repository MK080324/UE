import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { StateEffect, StateField, RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView } from "@codemirror/view";
import type { Extension } from "@codemirror/state";
import { getCurrentTheme } from "../theme/engine";
import type { TokenColors } from "../theme/types";

const MIN_GRADIENT_LENGTH = 3;

export interface SyntaxToken {
  start_line: number;
  start_col: number;
  end_line: number;
  end_col: number;
  token_type: string;
}

export interface SyntaxTokensPayload {
  path: string;
  tokens: SyntaxToken[];
  version: number;
}

function tokenClass(tokenType: string): string {
  switch (tokenType) {
    case "keyword":
      return "tok-keyword";
    case "string":
      return "tok-string";
    case "number":
      return "tok-number";
    case "comment":
      return "tok-comment";
    case "type":
      return "tok-typeName";
    case "function":
      return "tok-function";
    case "variable":
      return "tok-variableName";
    case "operator":
      return "tok-operator";
    case "punctuation":
      return "tok-punctuation";
    case "property":
      return "tok-propertyName";
    case "constant":
      return "tok-constant";
    default:
      return `tok-${tokenType}`;
  }
}

const setTokenDecorations = StateEffect.define<DecorationSet>();

const tokenDecorationField = StateField.define<DecorationSet>({
  create() {
    return Decoration.none;
  },
  update(decos, tr) {
    for (const effect of tr.effects) {
      if (effect.is(setTokenDecorations)) {
        return effect.value;
      }
    }
    if (tr.docChanged) {
      return decos.map(tr.changes);
    }
    return decos;
  },
  provide(f) {
    return EditorView.decorations.from(f);
  },
});

export function syntaxTokenExtension(): Extension {
  return tokenDecorationField;
}

export function applySyntaxTokens(
  view: EditorView,
  tokens: SyntaxToken[],
  bufferStartLine: number,
): void {
  const builder = new RangeSetBuilder<Decoration>();
  const doc = view.state.doc;

  const sorted = [...tokens].sort((a, b) => {
    if (a.start_line !== b.start_line) return a.start_line - b.start_line;
    return a.start_col - b.start_col;
  });

  for (const token of sorted) {
    const localStartLine = token.start_line - bufferStartLine + 1;
    const localEndLine = token.end_line - bufferStartLine + 1;

    if (localStartLine < 1 || localStartLine > doc.lines) continue;
    if (localEndLine < 1) continue;

    try {
      const startLine = doc.line(Math.min(localStartLine, doc.lines));
      const endLine = doc.line(Math.min(localEndLine, doc.lines));

      const from = startLine.from + token.start_col;
      const to = endLine.from + token.end_col;

      const clampedFrom = Math.max(0, Math.min(from, doc.length));
      const clampedTo = Math.max(clampedFrom, Math.min(to, doc.length));

      if (clampedFrom < clampedTo) {
        let cls = tokenClass(token.token_type);
        const len = clampedTo - clampedFrom;
        if (
          len >= MIN_GRADIENT_LENGTH &&
          getCurrentTheme().gradients[
            token.token_type as keyof TokenColors
          ]
        ) {
          cls += ` ue-grad-${token.token_type}`;
        }
        builder.add(
          clampedFrom,
          clampedTo,
          Decoration.mark({ class: cls }),
        );
      }
    } catch {
      // Skip invalid positions
    }
  }

  view.dispatch({
    effects: setTokenDecorations.of(builder.finish()),
  });
}

export function listenSyntaxTokens(
  filePath: string,
  callback: (payload: SyntaxTokensPayload) => void,
): Promise<UnlistenFn> {
  return listen<SyntaxTokensPayload>("syntax-tokens", (event) => {
    if (event.payload.path === filePath) {
      callback(event.payload);
    }
  });
}
