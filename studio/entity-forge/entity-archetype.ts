export interface EntityArchetype {
  archetypeId: string;
  displayName: string;
  category: string;
  tags: string[];
  defaultComponents: Record<string, Record<string, unknown>>;
}

export interface ForgedEntityInstance {
  uid: string;
  archetypeId: string;
  name: string;
  tags: string[];
  components: Record<string, Record<string, unknown>>;
}
