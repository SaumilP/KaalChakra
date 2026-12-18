// KaalChakra v3 hero: a GPU particle wheel (24 spokes) that morphs into a lotus as the page scrolls.
// Original geometry and shaders. Three.js is MIT. Progressive enhancement: if WebGL is unavailable the SVG wheel stays.
// Mounted by boot.js onto `canvas.v3-gl`; nothing runs on other pages. Build: see v3-src/README.md.
import {
  WebGLRenderer, Scene, PerspectiveCamera, Group, BufferGeometry, BufferAttribute,
  ShaderMaterial, AdditiveBlending, Points, Vector2,
} from "three";

const TAU = Math.PI * 2;
let seed = 7;
const rnd = () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
const gauss = () => (rnd() + rnd() + rnd() - 1.5) / 1.5;

function wheel(n) {
  const p = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    const r = rnd(), a = rnd() * TAU;
    let x, y, R;
    const z = gauss() * 0.035;
    if (r < 0.3) { R = 1 + gauss() * 0.012; x = Math.cos(a) * R; y = Math.sin(a) * R; }
    else if (r < 0.42) { R = 0.9 + gauss() * 0.01; x = Math.cos(a) * R; y = Math.sin(a) * R; }
    else if (r < 0.56) { R = 0.58 + gauss() * 0.01; x = Math.cos(a) * R; y = Math.sin(a) * R; }
    else if (r < 0.84) {
      const k = Math.floor(rnd() * 24), t = rnd(), ang = (k / 24) * TAU;
      R = 0.14 + t * 0.78; const w = (1 - t * 0.55) * 0.012 * gauss();
      x = Math.cos(ang) * R - Math.sin(ang) * w; y = Math.sin(ang) * R + Math.cos(ang) * w;
    } else if (r < 0.92) { R = Math.sqrt(rnd()) * 0.14; x = Math.cos(a) * R; y = Math.sin(a) * R; }
    else {
      const k = Math.floor(rnd() * 72), t = rnd(), ang = (k / 72) * TAU;
      R = 1.08 + t * (k % 3 ? 0.07 : 0.17); x = Math.cos(ang) * R; y = Math.sin(ang) * R;
    }
    p[i * 3] = x; p[i * 3 + 1] = y; p[i * 3 + 2] = z;
  }
  return p;
}
function lotus(n) {
  const p = new Float32Array(n * 3);
  for (let i = 0; i < n; i++) {
    const layer = Math.floor(rnd() * 4), petals = [8, 8, 12, 16][layer];
    const scale = [0.55, 0.78, 0.95, 1.1][layer], lift = [0.5, 0.32, 0.16, 0][layer];
    const k = Math.floor(rnd() * petals), base = (k / petals) * TAU + layer * 0.2;
    const t = rnd(), s = (rnd() - 0.5) * 2;
    const len = t * scale, width = Math.sin(t * Math.PI) * 0.17 * scale * (1 - t * 0.2);
    const edge = rnd() < 0.55 ? Math.sign(s) : s;
    const ca = Math.cos(base), sa = Math.sin(base);
    p[i * 3] = ca * len - sa * edge * width;
    p[i * 3 + 1] = sa * len + ca * edge * width;
    p[i * 3 + 2] = lift + Math.sin(t * Math.PI) * 0.18 * (1 - layer * 0.12) + gauss() * 0.02;
    if (rnd() < 0.06) { const R = Math.sqrt(rnd()) * 0.16, a = rnd() * TAU; p[i * 3] = Math.cos(a) * R; p[i * 3 + 1] = Math.sin(a) * R; p[i * 3 + 2] = 0.55 + gauss() * 0.02; }
  }
  return p;
}

const VERT = `
attribute vec3 aB; attribute vec2 aR;
uniform float uMorph, uTime, uPx, uSize; uniform vec2 uMouse;
varying vec3 vCol; varying float vA;
float ease(float t){ return t*t*(3.0-2.0*t); }
void main(){
  float m = clamp(uMorph - aR.x*0.35, 0.0, 1.0);
  float s = ease(clamp(m/0.65, 0.0, 1.0));
  vec3 p = mix(position, aB, s);
  float transit = sin(clamp(uMorph, 0.0, 1.0)*3.14159);
  p += vec3(sin(aR.x*91.3+aR.y*17.7), cos(aR.y*63.1-aR.x*11.9), sin(aR.x*37.7+aR.y*53.3))*transit*0.3*(0.4+aR.x);
  p += normalize(p+0.0001)*sin(uTime*0.7+aR.y*6.283)*0.006;
  vec2 d = p.xy - uMouse*vec2(1.2,1.2);
  float rep = exp(-dot(d,d)*7.0)*0.14;
  p.xy += normalize(d+0.0001)*rep;
  vec4 mv = modelViewMatrix*vec4(p,1.0);
  gl_Position = projectionMatrix*mv;
  float tw = 0.65+0.35*sin(uTime*1.6+aR.x*40.0);
  gl_PointSize = uSize*uPx*(0.7+aR.y*1.1)*tw*(5.2/-mv.z)*(1.0+rep*4.0);
  float r = clamp(length(p.xy)/1.2, 0.0, 1.0), y = clamp(p.y*0.5+0.5, 0.0, 1.0);
  vec3 gold = vec3(1.0,0.84,0.52), amber = vec3(0.96,0.56,0.16), ember = vec3(0.89,0.25,0.12);
  vec3 c = mix(ember, amber, smoothstep(0.1,0.75,r));
  vCol = mix(c, gold, smoothstep(0.7,1.0,r)*0.6 + y*0.25);
  vA = 0.55+0.45*tw;
}`;
const FRAG = `
varying vec3 vCol; varying float vA;
void main(){
  float d = length(gl_PointCoord-0.5);
  float a = smoothstep(0.5,0.0,d); a *= a;
  gl_FragColor = vec4(vCol*1.15, a*vA);
}`;

export function mount(canvas) {
  const host = canvas.closest(".intro") || canvas.parentElement;
  const root = document.documentElement;
  const reduce = () => matchMedia("(prefers-reduced-motion: reduce)").matches || root.getAttribute("data-motion") === "reduce";
  const coarse = matchMedia("(pointer: coarse)").matches;
  const small = Math.min(innerWidth, innerHeight) < 700;
  const N = small ? 22000 : 60000;

  let renderer;
  try {
    renderer = new WebGLRenderer({ canvas, antialias: false, alpha: true, powerPreference: "high-performance" });
  } catch (e) { return null; }
  if (!renderer.getContext()) return null;

  const scene = new Scene();
  const camera = new PerspectiveCamera(38, 1, 0.1, 50);
  camera.position.set(0, 0, 5.2);
  const group = new Group();
  scene.add(group);
  const geo = new BufferGeometry();
  geo.setAttribute("position", new BufferAttribute(wheel(N), 3));
  geo.setAttribute("aB", new BufferAttribute(lotus(N), 3));
  const rr = new Float32Array(N * 2);
  for (let i = 0; i < rr.length; i++) rr[i] = rnd();
  geo.setAttribute("aR", new BufferAttribute(rr, 2));
  const mat = new ShaderMaterial({
    transparent: true, depthWrite: false, blending: AdditiveBlending,
    uniforms: { uMorph: { value: 0 }, uTime: { value: 0 }, uPx: { value: 1 }, uMouse: { value: new Vector2() }, uSize: { value: small ? 2.6 : 2.1 } },
    vertexShader: VERT, fragmentShader: FRAG,
  });
  group.add(new Points(geo, mat));

  const pointer = { x: 0, y: 0, sx: 0, sy: 0 };
  const onMove = (e) => {
    if (coarse) return;
    const r = canvas.getBoundingClientRect();
    pointer.x = ((e.clientX - r.left) / r.width) * 2 - 1;
    pointer.y = -(((e.clientY - r.top) / r.height) * 2 - 1);
  };
  addEventListener("pointermove", onMove, { passive: true });

  const size = () => {
    const w = Math.max(1, canvas.clientWidth), h = Math.max(1, canvas.clientHeight);
    const dpr = Math.min(devicePixelRatio || 1, small ? 1.5 : 2);
    renderer.setPixelRatio(dpr);
    renderer.setSize(w, h, false);
    camera.aspect = w / h; camera.updateProjectionMatrix();
    mat.uniforms.uPx.value = dpr;
  };
  const ro = new ResizeObserver(() => { size(); frame(performance.now()); });
  ro.observe(canvas);
  size();

  let visible = true, raf = 0, clock = 0, last = performance.now();
  const morphOf = () => Math.min(1, Math.max(0, scrollY / Math.max(1, host.offsetHeight * 0.9)));
  function frame(now) {
    const dt = Math.min(0.05, (now - last) / 1000); last = now; clock += dt;
    pointer.sx += (pointer.x - pointer.sx) * 0.08; pointer.sy += (pointer.y - pointer.sy) * 0.08;
    const m = morphOf();
    mat.uniforms.uMorph.value = m;
    mat.uniforms.uTime.value = clock;
    mat.uniforms.uMouse.value.set(pointer.sx, pointer.sy);
    group.rotation.z = reduce() ? 0 : clock * 0.045 * (1 - m);
    group.rotation.y = pointer.sx * 0.16; group.rotation.x = -pointer.sy * 0.1;
    renderer.render(scene, camera);
  }
  function tick(now) { raf = 0; frame(now); if (visible && !document.hidden && !reduce()) raf = requestAnimationFrame(tick); }
  const kick = () => { if (!raf) { last = performance.now(); raf = requestAnimationFrame(tick); } };
  const io = new IntersectionObserver((es) => { visible = es[0].isIntersecting; if (visible) kick(); }, { threshold: 0 });
  io.observe(host);
  const onVis = () => { if (!document.hidden) kick(); };
  document.addEventListener("visibilitychange", onVis);
  const onScroll = () => { if (reduce()) frame(performance.now()); };
  addEventListener("scroll", onScroll, { passive: true });
  frame(performance.now());
  if (!reduce()) kick();

  host.classList.add("v3-on");
  return () => {
    cancelAnimationFrame(raf); ro.disconnect(); io.disconnect();
    removeEventListener("pointermove", onMove); removeEventListener("scroll", onScroll);
    document.removeEventListener("visibilitychange", onVis);
    geo.dispose(); mat.dispose(); renderer.dispose();
    host.classList.remove("v3-on");
  };
}
window.__kcV3 = { mount };
