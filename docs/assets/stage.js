(() => {
  const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
  if (motion.matches) return;

  const hero = document.querySelector(".hero");
  const artwork = hero.querySelector(".record img");
  const toggle = document.querySelector("#scene-toggle");
  const seek = document.querySelector("#seek");
  const chapters = [hero, ...document.querySelectorAll("main > .chapter")];
  const runtime = new URL("./vendor/three.min.js", document.currentScript.src);

  const canvas = document.createElement("canvas");
  canvas.className = "stage-world";
  canvas.setAttribute("aria-hidden", "true");
  const options = { antialias: true, powerPreference: "low-power" };
  const gl = canvas.getContext("webgl2", options) ?? canvas.getContext("webgl", options);
  if (!gl) return;

  const script = document.createElement("script");
  script.src = runtime;
  script.addEventListener("load", async () => {
    try {
      await artwork.decode();
      if (window.THREE) mountStage(window.THREE);
    } catch {
      // Keep the poster and page controls available if WebGL cannot start.
    }
  }, { once: true });
  document.head.append(script);

  function buildListeningRoom(THREE) {
    const world = new THREE.Group();
    const turntable = new THREE.Group();
    const platter = new THREE.Group();
    world.add(turntable, platter);

    const metal = new THREE.MeshStandardMaterial({ color: 0xc9aa8d, metalness: .57, roughness: .31 });
    const black = new THREE.MeshStandardMaterial({ color: new THREE.Color(.024, .020, .026), metalness: .27, roughness: .56 });
    const rim = new THREE.MeshStandardMaterial({ color: new THREE.Color(.145, .080, .061), metalness: .5, roughness: .43 });
    const copper = new THREE.MeshStandardMaterial({ color: 0x985f47, metalness: .4, roughness: .46 });
    const pilot = new THREE.MeshBasicMaterial({ color: 0xf7ae86 });

    function cylinder(radius, height, material, x, y, z, segments = 48) {
      const mesh = new THREE.Mesh(
        new THREE.CylinderGeometry(radius, radius, height, segments).rotateX(Math.PI / 2),
        material,
      );
      mesh.position.set(x, y, z);
      return mesh;
    }

    const caseShape = new THREE.Shape();
    const left = -2.77;
    const right = 3.34;
    const bottom = -2.7;
    const top = 2.71;
    const corner = .17;
    caseShape.moveTo(left + corner, bottom);
    caseShape.lineTo(right - corner, bottom);
    caseShape.quadraticCurveTo(right, bottom, right, bottom + corner);
    caseShape.lineTo(right, top - corner);
    caseShape.quadraticCurveTo(right, top, right - corner, top);
    caseShape.lineTo(left + corner, top);
    caseShape.quadraticCurveTo(left, top, left, top - corner);
    caseShape.lineTo(left, bottom + corner);
    caseShape.quadraticCurveTo(left, bottom, left + corner, bottom);

    const deck = new THREE.Mesh(
      new THREE.ExtrudeGeometry(caseShape, {
        depth: .25,
        bevelSize: .07,
        bevelThickness: .05,
        bevelSegments: 3,
        curveSegments: 8,
      }),
      [black, rim],
    );
    deck.position.z = -.49;
    const lip = new THREE.LineLoop(
      new THREE.BufferGeometry().setFromPoints(caseShape.getPoints(12)),
      new THREE.LineBasicMaterial({ color: 0xac7863, transparent: true, opacity: .5 }),
    );
    lip.position.z = -.173;
    turntable.add(deck, lip);
    turntable.add(cylinder(2.48, .16, rim, 0, 0, -.115, 128));
    platter.add(cylinder(2.43, .07, black, 0, 0, -.012, 128));

    // The metal catches the key light on the machined, rotating platter rim.
    const strobe = new THREE.InstancedMesh(new THREE.BoxGeometry(.054, .023, .042), metal, 96);
    const notch = new THREE.Object3D();
    for (let i = 0; i < strobe.count; i += 1) {
      const angle = i * 2 * Math.PI / strobe.count;
      notch.position.set(2.454 * Math.cos(angle), 2.454 * Math.sin(angle), -.058);
      notch.rotation.z = angle;
      notch.updateMatrix();
      strobe.setMatrixAt(i, notch.matrix);
    }
    platter.add(strobe);

    const texture = new THREE.Texture(artwork);
    texture.anisotropy = 4;
    texture.needsUpdate = true;
    const vinylMaterial = new THREE.ShaderMaterial({
      uniforms: {
        sleeve: { value: texture },
        spin: { value: 0 },
        lightAngle: { value: .72 },
        pulse: { value: 0 },
      },
      vertexShader: `
        varying vec2 uvRecord;
        void main() {
          uvRecord = uv;
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,
      fragmentShader: `
        uniform sampler2D sleeve;
        uniform float spin, lightAngle, pulse;
        varying vec2 uvRecord;
        void main() {
          vec4 ink = texture2D(sleeve, uvRecord);
          if (ink.a < .035) discard;
          vec2 point = (uvRecord - .5) * 2.0;
          float radius = length(point);
          float angle = atan(point.y, point.x) + spin - lightAngle;
          float rim = smoothstep(.30, .35, radius) * (1.0 - smoothstep(.88, .921, radius));
          float gleam = pow(max(0.0, cos(angle)), 14.0)
                      + .35 * pow(max(0.0, cos(angle + 2.47)), 22.0);
          float grooves = .64 + .36 * sin(radius * 325.0);
          vec3 light = vec3(.26, .16, .115) * gleam * grooves * rim * (1.0 + pulse * .45);
          gl_FragColor = vec4(ink.rgb + light, ink.a);
        }
      `,
      transparent: true,
    });
    const vinyl = new THREE.Mesh(new THREE.PlaneGeometry(5.32, 5.32), vinylMaterial);
    vinyl.position.z = .037;
    platter.add(vinyl);
    turntable.add(cylinder(.033, .103, metal, 0, 0, .068));

    const tonearmBase = new THREE.Group();
    tonearmBase.position.set(-1.98, 2.13, 0);
    tonearmBase.scale.x = -1;
    turntable.add(tonearmBase);
    tonearmBase.add(cylinder(.32, .19, black, 0, 0, -.059));
    tonearmBase.add(cylinder(.25, .16, rim, 0, 0, .078));
    const arm = new THREE.Group();
    arm.position.z = .21;
    tonearmBase.add(arm);
    arm.add(cylinder(.156, .15, metal, 0, 0, .045));
    const armPath = new THREE.CatmullRomCurve3([
      new THREE.Vector3(.057, .36, .076),
      new THREE.Vector3(0, 0, .10),
      new THREE.Vector3(-.43, -.77, .11),
      new THREE.Vector3(-.64, -1.15, .08),
      new THREE.Vector3(-.88, -1.33, .035),
    ]);
    arm.add(new THREE.Mesh(new THREE.TubeGeometry(armPath, 30, .044, 10, false), metal));
    const head = new THREE.Mesh(new THREE.BoxGeometry(.17, .34, .11), copper);
    head.position.set(-.96, -1.4, .02);
    head.rotation.z = -.68;
    arm.add(head);
    const counterweight = cylinder(.119, .23, rim, .067, .31, .075);
    counterweight.rotation.x = Math.PI / 2;
    arm.add(counterweight);
    const stylus = new THREE.Mesh(new THREE.ConeGeometry(.031, .066, 10).rotateX(-Math.PI / 2), metal);
    stylus.position.set(-.97, -1.44, -.053);
    arm.add(stylus);

    turntable.add(
      cylinder(.182, .10, metal, 2.86, -2.18, -.147),
      cylinder(.052, .035, pilot, 2.45, -2.18, -.188),
    );
    for (const [x, y] of [[-2.52, -2.46], [-2.52, 2.46], [3.09, -2.46], [3.09, 2.46]]) {
      turntable.add(cylinder(.05, .012, rim, x, y, -.177, 16));
    }
    return { world, platter, vinylMaterial, arm, pilot };
  }

  function buildAtmosphere(THREE) {
    const haze = new THREE.ShaderMaterial({
      uniforms: {
        time: { value: 0 },
        aspect: { value: 1 },
        lamp: { value: new THREE.Vector2(.72, .64) },
        warmth: { value: 1 },
        pulse: { value: 0 },
      },
      vertexShader: `
        varying vec2 surface;
        void main() { surface = uv; gl_Position = vec4(position.xy, 0.999, 1.0); }
      `,
      fragmentShader: `
        varying vec2 surface;
        uniform vec2 lamp;
        uniform float time, aspect, warmth, pulse;
        float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
        float noise(vec2 p) {
          vec2 cell = floor(p), f = fract(p);
          f = f*f*(3.0-2.0*f);
          return mix(mix(hash(cell), hash(cell+vec2(1,0)), f.x),
                     mix(hash(cell+vec2(0,1)), hash(cell+vec2(1,1)), f.x), f.y);
        }
        void main() {
          vec2 p = (surface - lamp) * vec2(aspect, 1.0);
          float veil = noise(surface * vec2(5.6, 3.7) + vec2(time * .05, 0.0));
          veil += .38 * noise(surface * 13.0 - vec2(time * .031, time * .018));
          float pool = exp(-2.28 * dot(p, p));
          float beam = exp(-12.0 * abs(p.x + .39 * p.y)) * smoothstep(-.86, .03, p.y);
          vec3 shade = vec3(.031, .033, .047);
          vec3 copper = mix(vec3(.062, .051, .071), vec3(.163, .076, .049), warmth);
          vec3 light = copper * (pool * (.52 + veil * .62) + beam * (.21 + pulse * .22));
          float edges = .74 + .26 * smoothstep(.0, .55, surface.y);
          gl_FragColor = vec4((shade + light) * edges, 1.0);
        }
      `,
      depthWrite: false,
      depthTest: false,
    });
    const backdrop = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), haze);
    backdrop.frustumCulled = false;
    backdrop.renderOrder = -10;

    const cloud = new THREE.BufferGeometry();
    const positions = [];
    const seeds = [];
    for (let i = 0; i < 200; i += 1) {
      positions.push(14 * Math.random() - 7, 9 * Math.random() - 4.5, 8.2 * Math.random() - 6);
      seeds.push(Math.random());
    }
    cloud.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    cloud.setAttribute("seed", new THREE.Float32BufferAttribute(seeds, 1));
    const dust = new THREE.ShaderMaterial({
      uniforms: { time: { value: 0 }, pixelRatio: { value: 1 }, pulse: { value: 0 } },
      vertexShader: `
        attribute float seed;
        uniform float time, pixelRatio, pulse;
        varying float alpha;
        void main() {
          vec3 p = position;
          p.x += sin(time * .29 + seed * 31.0) * .46;
          p.y = mod(p.y + 4.5 + time * (.09 + seed * .13), 9.0) - 4.5;
          vec4 view = modelViewMatrix * vec4(p, 1.0);
          gl_Position = projectionMatrix * view;
          gl_PointSize = pixelRatio * clamp((5.0 + seed * 17.0) / -view.z, 1.1, 4.4);
          float wavering = .55 + .45 * sin(seed * 51.0 + time * .65);
          float edge = smoothstep(-4.5, -3.7, p.y) * (1.0 - smoothstep(3.7, 4.5, p.y));
          alpha = edge * wavering * (.19 + seed * .3 + pulse * .12);
        }
      `,
      fragmentShader: `
        varying float alpha;
        void main() {
          float radius = length(gl_PointCoord - .5);
          float glow = pow(1.0 - smoothstep(.03, .5, radius), 1.6);
          gl_FragColor = vec4(.98, .64, .44, glow * alpha);
        }
      `,
      transparent: true,
      depthWrite: false,
    });
    const particles = new THREE.Points(cloud, dust);
    particles.frustumCulled = false;
    return { backdrop, haze, dust, particles };
  }

  function buildSignal(THREE) {
    const signal = new THREE.Group();
    const lines = [];
    for (let lane = 0; lane < 3; lane += 1) {
      const geometry = new THREE.BufferGeometry();
      const points = new THREE.BufferAttribute(new Float32Array(96 * 3), 3);
      geometry.setAttribute("position", points);
      const material = new THREE.LineBasicMaterial({
        color: lane === 1 ? 0xe99e84 : 0x929bbc,
        transparent: true,
        opacity: 0,
        depthWrite: false,
      });
      const line = new THREE.Line(geometry, material);
      line.frustumCulled = false;
      signal.add(line);
      lines.push(line);
    }

    return {
      signal,
      shape(time, strength, pulse) {
        signal.visible = strength > .01;
        if (!signal.visible) return;

        for (const [lane, line] of lines.entries()) {
          const points = line.geometry.attributes.position;
          for (let i = 0; i < points.count; i += 1) {
            const x = i / (points.count - 1);
            const envelope = Math.sin(Math.PI * x) ** 2;
            const beat = Math.sin(15 * x - time * 1.6 + lane * .6);
            const carrier = Math.sin(73 * x - time * 2.15 + lane * .25);
            const y = envelope * (.19 + pulse * .15) * (beat + carrier * .27);
            points.setXYZ(i, -.18 + x * 5.2, y + (lane - 1) * .23, 2.4);
          }
          points.needsUpdate = true;
          line.material.opacity = strength * (lane === 1 ? .81 : .39);
        }
      },
    };
  }

  function mountStage(THREE) {
    const renderer = new THREE.WebGLRenderer({ canvas, context: gl });
    renderer.outputEncoding = THREE.sRGBEncoding;
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(41, 1, .1, 35);
    const { world, platter, vinylMaterial, arm, pilot } = buildListeningRoom(THREE);
    const { backdrop, haze, dust, particles } = buildAtmosphere(THREE);
    const { signal, shape } = buildSignal(THREE);

    const sodium = new THREE.DirectionalLight(0xffae84, 2.25);
    sodium.position.set(3, 4.5, 4);
    const fill = new THREE.DirectionalLight(0x9aa6ec, .67);
    fill.position.set(-5, .2, 2);
    scene.add(backdrop, world, particles, signal, sodium, fill, new THREE.HemisphereLight(0xb3bad4, 0x302022, .45));

    // Each chapter gives the same room a new camera angle and light temperature.
    const settings = [
      { x: .67, y: -.16, z: .00, pitch: -.29, yaw: -.32, roll: -.23, lens: 9.1, warmth: 1, signal: 0 },
      { x: 1.11, y: -.54, z: -.82, pitch: .34, yaw: -.53, roll: .21, lens: 8.0, warmth: .60, signal: 0 },
      { x: .91, y: .68, z: -2.32, pitch: -.53, yaw: .73, roll: -.49, lens: 8.7, warmth: .32, signal: 1 },
      { x: 1.03, y: -.64, z: -1.65, pitch: .20, yaw: .37, roll: -.11, lens: 9.8, warmth: .93, signal: 0 },
      { x: 1.24, y: -.28, z: -1.42, pitch: -.14, yaw: .91, roll: .27, lens: 9.3, warmth: .78, signal: .45 },
    ];
    const state = { ...settings[0] };
    let anchors = [];
    let from = settings[0];
    let to = from;
    let blend = 0;
    let frame = null;
    let previousTime = 0;
    let elapsed = 0;
    let pointerX = 0;
    let pointerY = 0;
    let pulse = 0;
    let userPaused = false;
    let contextLost = false;

    function readChapter() {
      if (!anchors.length) return;
      const y = window.scrollY;
      const index = Math.min(
        settings.length - 1,
        Math.max(0, anchors.findLastIndex((anchor) => y >= anchor)),
      );
      from = settings[index];
      to = settings[index + 1] ?? from;
      const start = anchors[index];
      const end = anchors[index + 1] ?? start + 1;
      const progress = Math.max(0, Math.min(1, (y - start) / (end - start)));
      blend = progress * progress * (3 - 2 * progress);
    }

    function draw() {
      const compact = camera.aspect < .9;
      camera.position.z = state.lens + (compact ? 1.45 : 0);
      const visibleHalfWidth = Math.tan(THREE.MathUtils.degToRad(camera.fov / 2)) * camera.position.z * camera.aspect;
      world.position.set(
        visibleHalfWidth * (state.x - (compact ? .05 : .18)) + pointerX * .14,
        state.y + (compact ? .75 : 0) - pointerY * .14,
        state.z,
      );
      world.rotation.set(state.pitch - pointerY * .16, state.yaw + pointerX * .18, state.roll);
      arm.rotation.z = stateArm;
      vinylMaterial.uniforms.spin.value = platter.rotation.z;
      vinylMaterial.uniforms.lightAngle.value = .74 + world.rotation.y + Math.sin(elapsed * .33) * .32;
      vinylMaterial.uniforms.pulse.value = pulse;
      haze.uniforms.lamp.value.set(Math.min(state.x * .37 + .43, .92) + pointerX * .036, .65 + pointerY * .035);
      haze.uniforms.warmth.value = state.warmth;
      haze.uniforms.pulse.value = pulse;
      haze.uniforms.time.value = dust.uniforms.time.value = elapsed;
      dust.uniforms.pulse.value = pulse;
      sodium.intensity = 1.75 + .55 * state.warmth + pulse * .45;
      pilot.color.setRGB(1, .62 + pulse * .23, .39 + pulse * .14);
      shape(elapsed, state.signal, pulse);
      renderer.render(scene, camera);
    }

    let stateArm = .56;
    function tick(time) {
      const dt = Math.max(0, Math.min((time - previousTime) / 1000, .05));
      previousTime = time;
      elapsed += dt;
      const ease = 1 - Math.exp(-dt * 3.2);
      for (const key of Object.keys(state)) {
        const destination = THREE.MathUtils.lerp(from[key], to[key], blend);
        state[key] += (destination - state[key]) * ease;
      }

      const playing = hero.hasAttribute("data-playing");
      const armTarget = playing ? .055 - (seek.valueAsNumber / Number(seek.max)) * .40 : .56;
      stateArm += (armTarget - stateArm) * ease;
      platter.rotation.z -= dt * (playing ? 1.4 : .35);
      pulse *= Math.exp(-dt * 4.5);
      draw();
      frame = window.requestAnimationFrame(tick);
    }

    function updatePlayback() {
      const paused = userPaused || motion.matches || contextLost;
      const shouldRun = !paused && !document.hidden;
      const label = userPaused ? "Resume scene" : "Pause scene";
      toggle.hidden = motion.matches || contextLost;
      toggle.toggleAttribute("data-paused", userPaused);
      toggle.setAttribute("aria-label", label);
      toggle.title = label;
      hero.toggleAttribute("data-scene-paused", paused);

      if (shouldRun && frame === null) {
        previousTime = performance.now();
        frame = window.requestAnimationFrame(tick);
      } else if (!shouldRun && frame !== null) {
        window.cancelAnimationFrame(frame);
        frame = null;
      }
    }

    function measure() {
      const width = canvas.clientWidth;
      const height = canvas.clientHeight;
      if (!width || !height) return;
      const pixelRatio = Math.min(window.devicePixelRatio, 1.5, Math.sqrt(2_600_000 / (width * height)));
      if (renderer.getPixelRatio() !== pixelRatio) renderer.setPixelRatio(pixelRatio);
      renderer.setSize(width, height, false);
      camera.aspect = haze.uniforms.aspect.value = width / height;
      dust.uniforms.pixelRatio.value = pixelRatio;
      camera.updateProjectionMatrix();
      anchors = [0, ...chapters.slice(1).map((chapter) =>
        chapter.getBoundingClientRect().top + window.scrollY - height * .36,
      )];
      readChapter();
      if (!contextLost) draw();
    }

    window.addEventListener("pointermove", (event) => {
      if (event.pointerType === "touch") return;
      pointerX = (event.clientX / window.innerWidth) * 2 - 1;
      pointerY = (event.clientY / window.innerHeight) * 2 - 1;
    }, { passive: true });
    document.documentElement.addEventListener("pointerleave", () => { pointerX = pointerY = 0; });
    hero.addEventListener("lyriccue", () => { pulse = 1; });
    window.addEventListener("scroll", readChapter, { passive: true });
    document.addEventListener("visibilitychange", updatePlayback);
    motion.addEventListener("change", updatePlayback);
    toggle.addEventListener("click", () => {
      userPaused = !userPaused;
      updatePlayback();
    });
    canvas.addEventListener("webglcontextlost", () => {
      contextLost = true;
      canvas.hidden = true;
      document.body.classList.remove("stage-live");
      updatePlayback();
    });
    canvas.addEventListener("webglcontextrestored", () => {
      contextLost = false;
      canvas.hidden = false;
      document.body.classList.add("stage-live");
      measure();
      updatePlayback();
    });

    document.body.prepend(canvas);
    measure();
    Object.assign(state, from);
    draw();
    const observer = new ResizeObserver(measure);
    observer.observe(document.querySelector("main"));
    observer.observe(canvas);
    document.body.classList.add("stage-live");
    if (window.scrollY < 40) document.body.classList.add("stage-enter");
    updatePlayback();
  }
})();
