export interface Vec2 {
  x: number;
  y: number;
}

export class Camera {
  public position: Vec2 = { x: 0, y: 0 };
  public zoom = 1;
  public rotation = 0;

  public setPosition(x: number, y: number): void {
    this.position.x = x;
    this.position.y = y;
  }

  public move(dx: number, dy: number): void {
    this.position.x += dx;
    this.position.y += dy;
  }

  public setZoom(zoom: number): void {
    this.zoom = Math.max(0.05, zoom);
  }

  public setRotation(radians: number): void {
    this.rotation = radians;
  }

  public worldToScreen(
    worldPoint: Vec2,
    viewportWidth: number,
    viewportHeight: number
  ): Vec2 {
    const dx = worldPoint.x - this.position.x;
    const dy = worldPoint.y - this.position.y;

    const cos = Math.cos(-this.rotation);
    const sin = Math.sin(-this.rotation);
    const rotX = dx * cos - dy * sin;
    const rotY = dx * sin + dy * cos;

    return {
      x: rotX * this.zoom + viewportWidth * 0.5,
      y: rotY * this.zoom + viewportHeight * 0.5,
    };
  }

  public screenToWorld(
    screenPoint: Vec2,
    viewportWidth: number,
    viewportHeight: number
  ): Vec2 {
    const scaledX = (screenPoint.x - viewportWidth * 0.5) / this.zoom;
    const scaledY = (screenPoint.y - viewportHeight * 0.5) / this.zoom;

    const cos = Math.cos(this.rotation);
    const sin = Math.sin(this.rotation);
    const worldX = scaledX * cos - scaledY * sin + this.position.x;
    const worldY = scaledX * sin + scaledY * cos + this.position.y;

    return { x: worldX, y: worldY };
  }
}
