export type NoteInline =
  | { type: "text"; text: string }
  | { type: "bold"; content: NoteInline[] }
  | { type: "italic"; content: NoteInline[] }
  | { type: "strike"; content: NoteInline[] }
  | { type: "code"; text: string }
  | { type: "link"; label: string; href: string }
  | { type: "break" };

export type NoteBlock =
  | { type: "heading"; level: 1 | 2 | 3; content: NoteInline[] }
  | { type: "paragraph"; content: NoteInline[] }
  | { type: "list"; ordered: boolean; items: NoteInline[][] }
  | { type: "quote"; content: NoteInline[] }
  | { type: "code"; text: string }
  | { type: "divider" };
