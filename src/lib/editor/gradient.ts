import {
  EditorView,
  Decoration,
  ViewPlugin,
  type DecorationSet,
  type ViewUpdate,
} from "@codemirror/view";
import { RangeSetBuilder } from "@codemirror/state";
import { syntaxTree } from "@codemirror/language";
import { tagHighlighter, tags, highlightTree } from "@lezer/highlight";
import type { Extension } from "@codemirror/state";
import { getCurrentTheme, themeChanged } from "../theme/engine";
import type { TokenColors } from "../theme/types";

const MIN_GRADIENT_LENGTH = 3;

const tokenTypeHighlighter = tagHighlighter([
  {
    tag: [
      tags.function(tags.variableName),
      tags.function(tags.propertyName),
    ],
    class: "function",
  },
  { tag: tags.keyword, class: "keyword" },
  { tag: tags.string, class: "string" },
  { tag: [tags.number, tags.integer, tags.float], class: "number" },
  {
    tag: [tags.lineComment, tags.blockComment, tags.comment],
    class: "comment",
  },
  { tag: tags.typeName, class: "type" },
  { tag: tags.operator, class: "operator" },
  {
    tag: [tags.punctuation, tags.bracket, tags.separator],
    class: "punctuation",
  },
  { tag: tags.propertyName, class: "property" },
  { tag: [tags.bool, tags.null, tags.atom], class: "constant" },
]);

function buildGradientDecorations(view: EditorView): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  const theme = getCurrentTheme();
  const tree = syntaxTree(view.state);

  for (const { from, to } of view.visibleRanges) {
    highlightTree(
      tree,
      tokenTypeHighlighter,
      (hFrom, hTo, classes) => {
        if (hTo - hFrom < MIN_GRADIENT_LENGTH) return;

        const tokenType = classes.split(" ")[0] as keyof TokenColors;
        if (!theme.gradients[tokenType]) return;

        builder.add(
          hFrom,
          hTo,
          Decoration.mark({ class: `ue-grad-${tokenType}` }),
        );
      },
      from,
      to,
    );
  }

  return builder.finish();
}

const gradientPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;

    constructor(view: EditorView) {
      this.decorations = buildGradientDecorations(view);
    }

    update(update: ViewUpdate): void {
      if (
        update.docChanged ||
        update.viewportChanged ||
        syntaxTree(update.state) !== syntaxTree(update.startState) ||
        update.transactions.some((tr) =>
          tr.effects.some((e) => e.is(themeChanged)),
        )
      ) {
        this.decorations = buildGradientDecorations(update.view);
      }
    }
  },
  {
    decorations: (v) => v.decorations,
  },
);

export function gradientExtension(): Extension {
  return gradientPlugin;
}
