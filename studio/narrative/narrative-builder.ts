import { StoryChoice, StoryGraph, StoryNode } from "./story-graph";

export interface StoryValidationReport {
  valid: boolean;
  errors: string[];
}

export class NarrativeBuilder {
  private graph: StoryGraph;

  constructor(storyId: string, title: string, startNodeId = "start") {
    this.graph = {
      storyId,
      title,
      version: 1,
      startNodeId,
      nodes: {},
    };
  }

  public setStartNode(nodeId: string): void {
    this.graph.startNodeId = nodeId;
  }

  public addNode(node: StoryNode): void {
    this.graph.nodes[node.id] = {
      ...node,
      eventPayload: node.eventPayload
        ? structuredClone(node.eventPayload)
        : undefined,
      choices: node.choices
        ? node.choices.map((c: StoryChoice) => ({
            ...c,
            setFlags: c.setFlags ? { ...c.setFlags } : undefined,
          }))
        : undefined,
    };
  }

  public removeNode(nodeId: string): void {
    delete this.graph.nodes[nodeId];
  }

  public validate(): StoryValidationReport {
    const errors: string[] = [];
    const nodeIds = new Set(Object.keys(this.graph.nodes));

    if (!nodeIds.has(this.graph.startNodeId)) {
      errors.push(
        `El nodo inicial "${this.graph.startNodeId}" no existe en la historia.`
      );
    }

    for (const node of Object.values(this.graph.nodes)) {
      if (node.nextNodeId && !nodeIds.has(node.nextNodeId)) {
        errors.push(
          `El nodo "${node.id}" apunta a un siguiente nodo inexistente: "${node.nextNodeId}".`
        );
      }

      if (node.choices) {
        for (const choice of node.choices) {
          if (choice.nextNodeId && !nodeIds.has(choice.nextNodeId)) {
            errors.push(
              `La opción "${choice.id}" en el nodo "${node.id}" apunta a un nodo inexistente: "${choice.nextNodeId}".`
            );
          }
        }
      }
    }

    return {
      valid: errors.length === 0,
      errors,
    };
  }

  public exportToJson(pretty = true): string {
    return JSON.stringify(structuredClone(this.graph), null, pretty ? 2 : 0);
  }
}
