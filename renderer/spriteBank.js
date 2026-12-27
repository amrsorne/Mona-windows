/** Sprite atlas fallback renderer (from Mona/Sources/SpriteBank.swift). */
const POSE_CLIPS = {
  creep: { frames: 24, seconds: 1.32, loop: true },
  trot: { frames: 16, seconds: 0.55, loop: true },
  sprint: { frames: 12, seconds: 0.32, loop: true },
  brake: { frames: 12, seconds: 0.32, loop: false },
  pivot: { frames: 12, seconds: 0.27, loop: false },
  groom: { frames: 192, seconds: 9.6, loop: false },
  idle: { frames: 32, seconds: 4.0, loop: true },
  walk: { frames: 16, seconds: 0.72, loop: true },
  run: { frames: 12, seconds: 0.44, loop: true },
  sniff: { frames: 20, seconds: 1.05, loop: false },
  left: { frames: 16, seconds: 0.42, loop: false },
  right: { frames: 16, seconds: 0.42, loop: false },
  both: { frames: 20, seconds: 0.52, loop: false },
  yarn: { frames: 16, seconds: 0.72, loop: true },
  roll: { frames: 24, seconds: 0.64, loop: true },
  sleep: { frames: 32, seconds: 3.6, loop: true },
  stretch: { frames: 24, seconds: 2.8, loop: true },
  meow: { frames: 28, seconds: 1.1, loop: false },
  dizzy: { frames: 48, seconds: 3.6, loop: false },
  sit: { frames: 32, seconds: 4.0, loop: true },
  purr: { frames: 40, seconds: 2.6, loop: false },
  lie: { frames: 32, seconds: 2.1, loop: false },
  loading: { frames: 32, seconds: 3.2, loop: true },
  wake: { frames: 42, seconds: 2.8, loop: false },
};

function frameKey(moment) {
  const clip = POSE_CLIPS[moment.pose] || POSE_CLIPS.idle;
  const progress = Math.max(0, moment.time) / clip.seconds;
  const t = clip.loop ? progress % 1 : Math.min(1, progress);
  const index = Math.min(clip.frames - 1, Math.floor(t * clip.frames));
  const directional =
    ["creep", "walk", "trot", "run", "sprint"].includes(moment.pose) ||
    moment.pose === "idle" ||
    moment.pose === "brake" ||
    moment.pose === "pivot";
  let view = 0;
  let flipped = false;
  if (directional) {
    view = Math.min(8, Math.round((Math.abs(moment.yaw) * 8) / Math.PI));
    flipped = moment.yaw < 0;
  } else {
    flipped = !["left", "right", "both", "meow"].includes(moment.pose) && moment.facingLeft;
  }
  return { pose: moment.pose, view, index, flipped, clip };
}

class SpriteBank {
  constructor(directory) {
    this.directory = directory;
    this.cache = new Map();
  }

  async loadSheet(pose, view) {
    const name = `${pose}-${view}`;
    if (this.cache.has(name)) return this.cache.get(name);
    const url = `file:///${this.directory.replace(/\\/g, "/")}/${name}.png`;
    const img = await new Promise((resolve, reject) => {
      const image = new Image();
      image.onload = () => resolve(image);
      image.onerror = reject;
      image.src = url;
    });
    this.cache.set(name, img);
    return img;
  }

  applyTrick(moment) {
    const m = { ...moment };
    if (m.trick && m.trick !== "none") {
      const u = m.trickPhase || 0;
      switch (m.trick) {
        case "knead":
        case "dance": {
          const beats = u * (m.trick === "knead" ? 4 : 5);
          m.pose = Math.floor(beats) % 2 === 0 ? "left" : "right";
          m.time = (beats % 1) * POSE_CLIPS[m.pose].seconds;
          break;
        }
        case "peek":
          m.pose = "groom";
          m.time = 2.65 + 0.93 * u;
          break;
        case "hug":
          m.pose = "purr";
          m.time = u * POSE_CLIPS.purr.seconds;
          break;
        case "flop":
          m.pose = "roll";
          m.time = u * POSE_CLIPS.roll.seconds;
          break;
        default:
          m.pose = "both";
          m.time = u * POSE_CLIPS.both.seconds;
      }
    }
    if (m.pose === "idle" || m.pose === "sit") {
      const e = m.expression || { detail: { x: 0, y: 0, z: 0, w: 0 }, body: { y: 0 }, face: { x: 0, w: 0 } };
      if (Math.abs(e.detail.y) > 0.15) {
        m.pose = e.detail.y < 0 ? "left" : "right";
        m.time = 0.21 * Math.abs(e.detail.y) * POSE_CLIPS[m.pose].seconds;
      } else if (e.face.x > 0.42 || e.face.w > 0.58) {
        m.time = 0.69 * POSE_CLIPS[m.pose].seconds;
      }
    }
    return m;
  }

  async draw(ctx, moment, size) {
    const m = this.applyTrick(moment);
    const key = frameKey(m);
    let sheet;
    try {
      sheet = await this.loadSheet(key.pose, key.view);
    } catch {
      sheet = await this.loadSheet("idle", 0);
    }
    const side = sheet.width / 4;
    const col = key.index % 4;
    const row = Math.floor(key.index / 4);

    ctx.clearRect(0, 0, size, size);
    ctx.save();
    // Mac uses scale(y: -1) because Core Graphics is Y-up. Canvas is already Y-down.
    if (key.flipped) {
      ctx.translate(size, 0);
      ctx.scale(-1, 1);
    }
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(sheet, col * side, row * side, side, side, 0, 0, size, size);
    ctx.restore();
  }
}

window.SpriteBank = SpriteBank;