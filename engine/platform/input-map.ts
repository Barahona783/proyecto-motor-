export type InputSourceKind = "key" | "button" | "axis";

export interface InputBinding {
  action: string;
  kind: InputSourceKind;
  code: string;
  scale?: number;
}

export interface ActionState {
  active: boolean;
  justPressed: boolean;
  justReleased: boolean;
  value: number;
}

export class InputMap {
  private bindings: InputBinding[] = [];
  private rawStates = new Map<string, boolean>();
  private rawAxes = new Map<string, number>();
  private actions = new Map<string, ActionState>();

  public bind(binding: InputBinding): void {
    this.bindings.push({
      ...binding,
      scale: binding.scale ?? 1,
    });
    if (!this.actions.has(binding.action)) {
      this.actions.set(binding.action, {
        active: false,
        justPressed: false,
        justReleased: false,
        value: 0,
      });
    }
  }

  public unbindAction(action: string): void {
    this.bindings = this.bindings.filter((b) => b.action !== action);
    this.actions.delete(action);
  }

  public clearBindings(): void {
    this.bindings = [];
    this.actions.clear();
  }

  public setDigitalInput(code: string, isDown: boolean): void {
    this.rawStates.set(code, isDown);
  }

  public setAxisInput(code: string, value: number): void {
    const clamped = Math.max(-1, Math.min(1, value));
    this.rawAxes.set(code, clamped);
  }

  public update(): void {
    const previousActive = new Map<string, boolean>();
    for (const [action, state] of this.actions.entries()) {
      previousActive.set(action, state.active);
    }

    const actionValues = new Map<string, number>();
    for (const action of this.actions.keys()) {
      actionValues.set(action, 0);
    }

    for (const binding of this.bindings) {
      const scale = binding.scale ?? 1;
      let contribution = 0;

      if (binding.kind === "key" || binding.kind === "button") {
        contribution = this.rawStates.get(binding.code) ? 1 * scale : 0;
      } else if (binding.kind === "axis") {
        contribution = (this.rawAxes.get(binding.code) ?? 0) * scale;
      }

      const current = actionValues.get(binding.action) ?? 0;
      // Combina múltiples entradas (ej. flecha izquierda o A o stick izquierdo)
      const combined = Math.max(-1, Math.min(1, current + contribution));
      actionValues.set(binding.action, combined);
    }

    for (const [action, val] of actionValues.entries()) {
      const wasActive = previousActive.get(action) ?? false;
      const nowActive = Math.abs(val) > 0.001;

      this.actions.set(action, {
        active: nowActive,
        justPressed: !wasActive && nowActive,
        justReleased: wasActive && !nowActive,
        value: val,
      });
    }
  }

  public getAction(action: string): ActionState {
    return (
      this.actions.get(action) ?? {
        active: false,
        justPressed: false,
        justReleased: false,
        value: 0,
      }
    );
  }

  public isActive(action: string): boolean {
    return this.getAction(action).active;
  }

  public justPressed(action: string): boolean {
    return this.getAction(action).justPressed;
  }

  public justReleased(action: string): boolean {
    return this.getAction(action).justReleased;
  }

  public getAxis(action: string): number {
    return this.getAction(action).value;
  }
}
