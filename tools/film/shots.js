// Where the camera is and what second it is, for every moment of the film.
(() => {
const { clamp, lerp, smooth } = LA, B = LA.blast;
const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k), dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2], cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], norm = a => { const l = Math.hypot(...a); return a.map(v => v / l); };
const spline = (keys, t) => { let i = 0; while (i < keys.length - 2 && t > keys[i + 1][0]) i++; const a = keys[Math.max(0, i - 1)], b = keys[i], c = keys[i + 1], d = keys[Math.min(keys.length - 1, i + 2)], u = clamp((t - b[0]) / (c[0] - b[0]), 0, 1), h = c[0] - b[0]; return b.slice(1).map((v, k) => { const m0 = (c[k + 1] - a[k + 1]) / (c[0] - a[0]) * h, m1 = (d[k + 1] - v) / (d[0] - b[0]) * h, u2 = u * u, u3 = u2 * u; return (2 * u3 - 3 * u2 + 1) * v + (u3 - 2 * u2 + u) * m0 + (-2 * u3 + 3 * u2) * c[k + 1] + (u3 - u2) * m1; }); };
const aim = (at, to, roll = 0) => { const f = norm(add(to, at, -1)), r0 = norm(cross(f, [0, 1, 0])), u0 = cross(r0, f), c = Math.cos(roll), s = Math.sin(roll); return { at, f, r: r0.map((q, i) => q * c + u0[i] * s), u: u0.map((q, i) => q * c - r0[i] * s) }; };
const AZ = 4.36, EL = 15.5 * Math.PI / 180; const X = LA.shots = { sun: [Math.sin(AZ) * Math.cos(EL), Math.sin(EL), -Math.cos(AZ) * Math.cos(EL)], spline, aim };
/** How far the shock wave in the air has got, km: Collins et al. 2005, equations 54, 57 and 62, with half the pressure (the paper's own correction). */
let reach = null; X.blast = T => { if (!reach) { const E = 4.759e23, w = Math.cbrt(E / 4.2e12); reach = [0]; let r = 8e3; for (let i = 0; i < 1800; i++) { const r1 = r / w, p = 75000 * 290 / (4 * r1) * (1 + 3 * Math.pow(290 / r1, 1.3)); r += 330 * Math.sqrt(1 + 3 * p / 7e5) * .1; reach.push(r / 1e3); } } const i = clamp(T * 10, 0, 1798), k = i | 0; return T <= 0 ? 0 : lerp(reach[k], reach[k + 1], i - k); };
/** Light of the fire: what its skin gives off times its size, so the shader only divides by the distance squared. */
const kelvin = k => { const c = [36.7, 54.9, 115.7].map((a, i) => a / (Math.exp([23.587, 26.16, 30.942][i] / k) - 1)), v = [1, Math.pow(c[1] / c[0], 1.7), Math.pow(c[2] / c[0], 1.45)], m = Math.max(1, v[1] * .8, v[2] * .7); return v.map(q => q / m); };
X.skinLight = T => Math.min(40 * Math.pow(B.skin(T) / 3, 7), 2500);
/** The iris of the camera: it follows the brightest thing in sight. For a moment after the flash it is still wide open. */
X.iris = (T, day = .62) => T <= 0 ? day : day * Math.min(1, Math.pow(5.4 / X.skinLight(T), .86)) * (1 + 90 * Math.exp(-T / .045));
X.fire = T => { if (T <= 0) return [0, 0, 0, 1]; const k = B.skin(T), R = T < 7.8 ? 156 * Math.pow(T / 7.8, .8) : lerp(156, 90, smooth(7.8, 16, T)), i = Math.PI * X.skinLight(T) * R * R; return [...kelvin(k).map(v => v * i), Math.max(R * .42, 1)].map((v, k) => k < 3 && T > 9 ? v * Math.exp(-(T - 9) / 2.6) : v); };   // after nine seconds the thrown rock stands between the fire and the rest of the world
const U0 = [.3536, .8660, -.3536], KM = 20;
/** From the edge of space to the sea, beside the asteroid, in real time. */
X.entry = { D: 6.8, at(t) {
  const T = Math.min(-6.82 + t, -.02), l = KM * -T, a = U0.map(v => v * l), k = spline([[0, -19, -6, 12, 2.5, 1.2, 2, -.46], [2.4, -26, 2, 18, 3, -2, 1.5, -.36], [4.6, -36, 19, 31, 1.5, -9, 0, -.22], [6.8, -60, 60, 76, 0, 0, 0, -.06]], t), at = add(a, k);
  const h = l * .866 - 6, on = clamp(Math.exp(-(h - 78) / 7), 0, 1), lit = Math.PI * 46 * 49 * Math.pow(on, .7), c = kelvin(6.4), front = add(a, U0, -7.5); return { shot: 'ENTRY', T, sweep: 0, ...aim(at, add(a, k.slice(3, 6)), k[6]), fov: .90, rock: [...a, 6], fire: [...c.map(v => v * lit), 7], near: 30, ex: .62 * Math.pow(1 + 11 * Math.pow(on, .7), -.72), warm: -.08 }; } };
X.contact = { D: 9.6, at(t) {
  const x = Math.max(t - 3.4, 0), T = t < 3.4 ? .03 + 7.6 * Math.pow(t / 3.4, 1.35) : 7.63 + 3.02 * x + .46 * x * x;
  const k = spline([[0, -88, 104, 268, 0, 10, 0], [3.4, -150, 148, 412, 0, 50, 0], [6, -230, 195, 560, 4, 74, -10], [9.6, -330, 262, 720, 10, 132, -20]], t);
  return { shot: 'CONTACT', T, ...aim(k.slice(0, 3), k.slice(3, 6), -.03), fov: .80, ex: X.iris(T), warm: -.10 }; } };
/** Ahead of the ground wave, from the coast to the valley 475 km south of the crater. */
X.travel = { D: 8.1, at(t) {
  const T = 44 + 51 * t / 8.1, front = 5 * T, k = spline([[0, 96, 62, 74, -.02, -.16], [2.2, 74, 36, 48, .02, -.10], [4.6, 47, 18, 22, .05, -.05], [6.6, 25, 9.5, 9, .06, -.02], [8.1, 5, 6.0, 3, .06, 0]], t), z = front + k[0], x = k[2], at = [x, k[1] - (x * x + z * z) / (2 * 6371), z], tilt = z / 6371, e = k[3] + tilt, to = [at[0] + Math.sin(k[4]) * Math.cos(e), at[1] + Math.sin(e), at[2] - Math.cos(k[4]) * Math.cos(e)];
  return { shot: 'TRAVEL', T, ...aim(at, to, .03 * Math.sin(t * .8)), fov: 1.0, ex: .66, warm: -.08 }; } };
})();
