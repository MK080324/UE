import { Compartment } from "@codemirror/state";
import { EditorView, lineNumbers, type ViewUpdate } from "@codemirror/view";
import type { Extension } from "@codemirror/state";
import {
  getViewport,
  gotoLine as gotoLineIPC,
} from "../bridge/viewport";
import type { UndoRedoResult } from "../bridge/edit";

const FETCH_THRESHOLD_SCREENS = 1;

export class LargeFileAdapter {
  private filePath: string;
  private _totalLines: number;
  private _bufferStartLine: number;
  private _bufferEndLine: number;
  private view: EditorView | null = null;
  private isFetching = false;
  private lineNumberCompartment = new Compartment();
  private visibleLines = 50;
  private onTotalLinesChange?: (total: number) => void;

  constructor(
    filePath: string,
    totalLines: number,
    bufferStart: number,
    bufferEnd: number,
    callbacks?: {
      onTotalLinesChange?: (total: number) => void;
    },
  ) {
    this.filePath = filePath;
    this._totalLines = totalLines;
    this._bufferStartLine = bufferStart;
    this._bufferEndLine = bufferEnd;
    this.onTotalLinesChange = callbacks?.onTotalLinesChange;
  }

  get totalLines(): number {
    return this._totalLines;
  }

  get bufferStartLine(): number {
    return this._bufferStartLine;
  }

  get bufferEndLine(): number {
    return this._bufferEndLine;
  }

  getExtensions(): Extension[] {
    return [
      this.lineNumberCompartment.of(
        lineNumbers({
          formatNumber: (n: number) =>
            String(n + this._bufferStartLine),
        }),
      ),
      EditorView.updateListener.of((update: ViewUpdate) => {
        if (update.viewportChanged) {
          this.updateVisibleLines();
          this.checkAndFetch();
        }
      }),
    ];
  }

  setView(view: EditorView): void {
    this.view = view;
    this.updateVisibleLines();
  }

  private updateVisibleLines(): void {
    if (!this.view) return;
    const { from, to } = this.view.viewport;
    const startLine = this.view.state.doc.lineAt(from).number;
    const endLine = this.view.state.doc.lineAt(to).number;
    this.visibleLines = Math.max(10, endLine - startLine + 1);
  }

  private async checkAndFetch(): Promise<void> {
    if (this.isFetching || !this.view) return;

    const { from, to } = this.view.viewport;
    const topLocalLine = this.view.state.doc.lineAt(from).number;
    const bottomLocalLine = this.view.state.doc.lineAt(to).number;
    const docLines = this.view.state.doc.lines;
    const threshold = this.visibleLines * FETCH_THRESHOLD_SCREENS;

    const needFetchUp =
      topLocalLine <= threshold && this._bufferStartLine > 0;
    const needFetchDown =
      docLines - bottomLocalLine <= threshold &&
      this._bufferEndLine < this._totalLines;

    if (!needFetchUp && !needFetchDown) return;

    const globalCenterLine =
      Math.floor((topLocalLine + bottomLocalLine) / 2) +
      this._bufferStartLine -
      1;

    const bufferSize = this.visibleLines * 5;
    const newStart = Math.max(
      0,
      globalCenterLine - Math.floor(bufferSize / 2),
    );
    const newEnd = Math.min(this._totalLines, newStart + bufferSize - 1);

    await this.fetchAndReplace(newStart, newEnd);
  }

  private async fetchAndReplace(
    newStart: number,
    newEnd: number,
  ): Promise<void> {
    if (this.isFetching || !this.view) return;
    this.isFetching = true;

    try {
      const result = await getViewport(this.filePath, newStart, newEnd);
      if (!this.view) return;

      const globalTopLine =
        this.view.state.doc.lineAt(this.view.viewport.from).number +
        this._bufferStartLine -
        1;

      this._bufferStartLine = result.start_line;
      this._bufferEndLine = result.end_line;
      this._totalLines = result.total_lines;

      this.view.dispatch({
        changes: {
          from: 0,
          to: this.view.state.doc.length,
          insert: result.content,
        },
        effects: this.lineNumberCompartment.reconfigure(
          lineNumbers({
            formatNumber: (n: number) =>
              String(n + this._bufferStartLine),
          }),
        ),
      });

      const newLocalLine = globalTopLine - this._bufferStartLine + 1;
      const clampedLine = Math.max(
        1,
        Math.min(newLocalLine, this.view.state.doc.lines),
      );
      const lineInfo = this.view.state.doc.line(clampedLine);
      this.view.dispatch({
        effects: EditorView.scrollIntoView(lineInfo.from, { y: "start" }),
      });

      this.onTotalLinesChange?.(this._totalLines);
    } finally {
      this.isFetching = false;
    }
  }

  async gotoLine(line: number): Promise<void> {
    if (!this.view) return;
    this.isFetching = true;

    try {
      const result = await gotoLineIPC(this.filePath, line);
      if (!this.view) return;

      this._bufferStartLine = result.start_line;
      this._bufferEndLine = result.end_line;
      this._totalLines = result.total_lines;

      this.view.dispatch({
        changes: {
          from: 0,
          to: this.view.state.doc.length,
          insert: result.content,
        },
        effects: this.lineNumberCompartment.reconfigure(
          lineNumbers({
            formatNumber: (n: number) =>
              String(n + this._bufferStartLine),
          }),
        ),
      });

      const localLine = line - this._bufferStartLine + 1;
      const clampedLine = Math.max(
        1,
        Math.min(localLine, this.view.state.doc.lines),
      );
      const lineInfo = this.view.state.doc.line(clampedLine);
      this.view.dispatch({
        effects: EditorView.scrollIntoView(lineInfo.from, { y: "center" }),
      });

      this.onTotalLinesChange?.(this._totalLines);
    } finally {
      this.isFetching = false;
    }
  }

  getScrollFraction(): number {
    if (!this.view || this._totalLines <= 1) return 0;
    const topLocalLine = this.view.state.doc.lineAt(
      this.view.viewport.from,
    ).number;
    const globalTop = topLocalLine + this._bufferStartLine - 1;
    return globalTop / (this._totalLines - 1);
  }

  async scrollToFraction(fraction: number): Promise<void> {
    const targetLine =
      Math.max(0, Math.round(fraction * (this._totalLines - 1)));
    await this.gotoLine(targetLine);
  }

  async applyUndoRedo(result: UndoRedoResult): Promise<void> {
    if (!result.success || !this.view) return;

    this._bufferStartLine = result.start_line;
    this._bufferEndLine = result.end_line;
    this._totalLines = result.total_lines;

    this.view.dispatch({
      changes: {
        from: 0,
        to: this.view.state.doc.length,
        insert: result.content,
      },
      effects: this.lineNumberCompartment.reconfigure(
        lineNumbers({
          formatNumber: (n: number) =>
            String(n + this._bufferStartLine),
        }),
      ),
    });

    this.onTotalLinesChange?.(this._totalLines);
  }

  async refreshViewport(): Promise<void> {
    if (!this.view) return;
    await this.gotoLine(this._bufferStartLine);
  }

  getViewportStart(): number {
    return this._bufferStartLine;
  }

  destroy(): void {
    this.view = null;
  }
}
