export type StoryNodeKind = "line" | "choice" | "event" | "end";

export interface StoryChoice {
  id: string;
  label: string;
  nextNodeId: string | null;
  setFlags?: Record<string, boolean | number | string>;
}

export interface StoryNode {
  id: string;
  kind: StoryNodeKind;
  speaker?: string;
  text?: string;
  eventName?: string;
  eventPayload?: Record<string, unknown>;
  choices?: StoryChoice[];
  nextNodeId?: string | null;
}

export interface StoryGraph {
  storyId: string;
  title: string;
  version: number;
  startNodeId: string;
  nodes: Record<string, StoryNode>;
}
