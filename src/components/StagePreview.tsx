import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import {
  BEAM_BASE_RADIUS,
  BEAM_END_RADIUS,
  BEAM_LENGTH,
  CAMERA_PRESETS,
  STAGE_FLOOR_Y,
  beamDirection,
  fixturePosition,
  isStageFixtureLit,
  projectBeamFloorSpot,
  type CameraPose,
  type CameraPreset,
} from "../lib/stage";
import type { FixtureSnapshot } from "../types";
import "./StagePreview.css";

interface StagePreviewProps {
  fixtures: FixtureSnapshot[];
  armed: boolean;
  blackout: boolean;
  cameraPreset?: CameraPreset;
  paused?: boolean;
  onTogglePause?: () => void;
}

const FRONT = new THREE.Vector3(0, 0, 1);
const CAMERA_DEFAULT: CameraPose = CAMERA_PRESETS.front;
const FIXTURE_SLOTS = 16;

function createBeamConeGeometry(baseRadius: number, endRadius: number): THREE.CylinderGeometry {
  const geometry = new THREE.CylinderGeometry(endRadius, baseRadius, 1, 48, 12, true);
  geometry.translate(0, 0.5, 0);
  geometry.rotateX(Math.PI / 2);
  return geometry;
}

function createBeamMaterial(kind: "core" | "outer"): THREE.ShaderMaterial {
  const isCore = kind === "core";
  return new THREE.ShaderMaterial({
    uniforms: {
      beamColor: { value: new THREE.Color(1, 1, 1) },
      level: { value: 0 },
      floorY: { value: STAGE_FLOOR_Y },
    },
    vertexShader: `
      varying vec3 vNormal;
      varying vec3 vView;
      varying vec3 vWorldPos;
      varying float vAlong;
      void main() {
        vec4 worldPos = modelMatrix * vec4(position, 1.0);
        vec4 viewPosition = viewMatrix * worldPos;
        vWorldPos = worldPos.xyz;
        vNormal = normalize(normalMatrix * normal);
        vView = -viewPosition.xyz;
        vAlong = position.z;
        gl_Position = projectionMatrix * viewPosition;
      }
    `,
    fragmentShader: isCore
      ? `
      uniform vec3 beamColor;
      uniform float level;
      uniform float floorY;
      varying vec3 vNormal;
      varying vec3 vView;
      varying vec3 vWorldPos;
      varying float vAlong;
      void main() {
        float viewDistance = max(length(vView), 0.0001);
        vec3 viewDirection = vView / viewDistance;
        float facing = abs(dot(normalize(vNormal), viewDirection));
        float radial = smoothstep(0.06, 0.72, facing);
        float originHot = 1.0 + 2.2 * exp(-vAlong * 10.0);
        float alongFade = mix(1.0, 0.40, smoothstep(0.0, 0.88, vAlong)) * (1.0 - smoothstep(0.84, 1.0, vAlong));
        float floorClip = smoothstep(floorY - 0.16, floorY + 0.22, vWorldPos.y);
        float nearFade = smoothstep(0.45, 1.8, viewDistance);
        float intensity = level * 0.44 * radial * originHot * alongFade * floorClip * nearFade;
        vec3 hotTint = mix(beamColor, vec3(1.0), exp(-vAlong * 8.0) * 0.7);
        gl_FragColor = vec4(hotTint, intensity);
      }
    `
      : `
      uniform vec3 beamColor;
      uniform float level;
      uniform float floorY;
      varying vec3 vNormal;
      varying vec3 vView;
      varying vec3 vWorldPos;
      varying float vAlong;
      void main() {
        float viewDistance = max(length(vView), 0.0001);
        vec3 viewDirection = vView / viewDistance;
        float facing = abs(dot(normalize(vNormal), viewDirection));
        float radial = smoothstep(0.0, 0.68, facing);
        float originHot = 1.0 + 1.4 * exp(-vAlong * 8.5);
        float alongFade = mix(1.0, 0.28, smoothstep(0.0, 0.9, vAlong)) * (1.0 - smoothstep(0.82, 1.0, vAlong));
        float floorClip = smoothstep(floorY - 0.16, floorY + 0.22, vWorldPos.y);
        float nearFade = smoothstep(0.5, 2.0, viewDistance);
        float intensity = level * 0.24 * radial * originHot * alongFade * floorClip * nearFade;
        gl_FragColor = vec4(beamColor, intensity);
      }
    `,
    transparent: true,
    depthTest: false,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.FrontSide,
    toneMapped: false,
  });
}

function createEmitterLensMaterial(): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: {
      beamColor: { value: new THREE.Color(1, 1, 1) },
      level: { value: 0 },
    },
    vertexShader: `
      varying vec2 vUv;
      void main() {
        vUv = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }
    `,
    fragmentShader: `
      uniform vec3 beamColor;
      uniform float level;
      varying vec2 vUv;
      void main() {
        vec2 centered = vUv * 2.0 - 1.0;
        float dist = length(centered);
        if (dist > 1.0) discard;
        float core = 1.0 - smoothstep(0.15, 1.0, dist);
        vec3 hotColor = mix(beamColor, vec3(1.0), 0.6 * core);
        float lensMultiplier = min(1.0, 0.45 + 0.55 * core);
        gl_FragColor = vec4(hotColor, level * lensMultiplier);
      }
    `,
    transparent: true,
    depthTest: false,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.DoubleSide,
    forceSinglePass: true,
    toneMapped: false,
  });
}

function createEmitterTipMaterial(): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: {
      beamColor: { value: new THREE.Color(1, 1, 1) },
      level: { value: 0 },
    },
    vertexShader: `
      varying vec3 vNormal;
      varying vec3 vView;
      void main() {
        vec4 viewPosition = modelViewMatrix * vec4(position, 1.0);
        vNormal = normalize(normalMatrix * normal);
        vView = -viewPosition.xyz;
        gl_Position = projectionMatrix * viewPosition;
      }
    `,
    fragmentShader: `
      uniform vec3 beamColor;
      uniform float level;
      varying vec3 vNormal;
      varying vec3 vView;
      void main() {
        float viewDistance = max(length(vView), 0.0001);
        vec3 viewDirection = vView / viewDistance;
        float facing = abs(dot(normalize(vNormal), viewDirection));
        float glow = 0.45 + 0.55 * pow(facing, 1.4);
        vec3 hotColor = mix(beamColor, vec3(1.0), 0.55);
        gl_FragColor = vec4(hotColor, level * min(1.0, glow * 0.92));
      }
    `,
    transparent: true,
    depthTest: false,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.FrontSide,
    toneMapped: false,
  });
}

function createFloorSpotMaterial(): THREE.ShaderMaterial {
  return new THREE.ShaderMaterial({
    uniforms: {
      spotColor: { value: new THREE.Color(1, 1, 1) },
      level: { value: 0 },
    },
    vertexShader: `
      varying vec2 vUv;
      void main() {
        vUv = uv;
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }
    `,
    fragmentShader: `
      uniform vec3 spotColor;
      uniform float level;
      varying vec2 vUv;
      void main() {
        vec2 p = vUv * 2.0 - 1.0;
        float r2 = dot(p, p);
        if (r2 > 1.0) discard;
        float edge = 1.0 - smoothstep(0.55, 1.0, sqrt(r2));
        float pool = exp(-r2 * 2.8) * 0.55 + exp(-r2 * 6.5) * 0.45;
        gl_FragColor = vec4(spotColor, level * pool * edge);
      }
    `,
    transparent: true,
    depthTest: false,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    side: THREE.DoubleSide,
    toneMapped: false,
  });
}

export function StagePreview({
  fixtures,
  armed,
  blackout,
  cameraPreset,
  paused: pausedProp,
  onTogglePause,
}: StagePreviewProps) {
  const hostRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const fixturesRef = useRef(fixtures);
  const pausedRef = useRef(false);
  const cameraRef = useRef<CameraPose>({ ...CAMERA_DEFAULT });
  const [internalPaused, setInternalPaused] = useState(false);
  const [activePreset, setActivePreset] = useState<CameraPreset | null>(cameraPreset ?? "front");
  const [cameraMenuOpen, setCameraMenuOpen] = useState(false);
  const [rendererError, setRendererError] = useState<string | null>(null);

  const isPaused = pausedProp ?? internalPaused;
  fixturesRef.current = fixtures;
  pausedRef.current = isPaused;

  useEffect(() => {
    if (!cameraPreset) return;
    cameraRef.current = { ...CAMERA_PRESETS[cameraPreset] };
    setActivePreset(cameraPreset);
  }, [cameraPreset]);

  const applyCameraPreset = (preset: CameraPreset) => {
    cameraRef.current = { ...CAMERA_PRESETS[preset] };
    setActivePreset(preset);
    setCameraMenuOpen(false);
  };

  const handleTogglePause = () => {
    if (onTogglePause) {
      onTogglePause();
    }
    if (pausedProp === undefined) {
      setInternalPaused((value) => !value);
    }
  };

  useEffect(() => {
    const host = hostRef.current;
    const canvas = canvasRef.current;
    if (!host || !canvas) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
    } catch (error) {
      setRendererError(error instanceof Error ? error.message : "WebGL tidak tersedia.");
      return;
    }
    renderer.setClearColor(0x000000, 1);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(48, 1, 0.1, 90);
    const target = new THREE.Vector3(0, 1.7, -3);

    const coreBeamGeometry = createBeamConeGeometry(BEAM_BASE_RADIUS * 0.72, BEAM_END_RADIUS * 0.52);
    const outerBeamGeometry = createBeamConeGeometry(BEAM_BASE_RADIUS * 1.05, BEAM_END_RADIUS * 0.98);
    const emitterTipGeometry = new THREE.CylinderGeometry(
      BEAM_BASE_RADIUS * 0.76,
      BEAM_BASE_RADIUS * 0.22,
      0.28,
      24,
      1,
      false,
    );
    emitterTipGeometry.translate(0, 0.12, 0);
    emitterTipGeometry.rotateX(Math.PI / 2);
    const emitterLensGeometry = new THREE.CircleGeometry(BEAM_BASE_RADIUS * 0.42, 24);
    const floorSpotGeometry = new THREE.PlaneGeometry(2, 2);
    floorSpotGeometry.rotateX(-Math.PI / 2);

    const beamGroups: THREE.Group[] = [];
    const fixtureOrigins: [number, number, number][] = [];
    const coreMaterials: THREE.ShaderMaterial[] = [];
    const outerMaterials: THREE.ShaderMaterial[] = [];
    const emitterTipMaterials: THREE.ShaderMaterial[] = [];
    const emitterLensMaterials: THREE.ShaderMaterial[] = [];
    const floorSpots: THREE.Mesh<THREE.PlaneGeometry, THREE.ShaderMaterial>[] = [];
    const floorSpotMaterials: THREE.ShaderMaterial[] = [];

    for (let index = 0; index < FIXTURE_SLOTS; index += 1) {
      const origin = fixturePosition(index);
      fixtureOrigins.push(origin);

      const group = new THREE.Group();
      group.position.set(...origin);

      const outerMaterial = createBeamMaterial("outer");
      const outerMesh = new THREE.Mesh(outerBeamGeometry, outerMaterial);
      outerMesh.scale.set(1, 1, BEAM_LENGTH);
      group.add(outerMesh);
      outerMaterials.push(outerMaterial);

      const coreMaterial = createBeamMaterial("core");
      const coreMesh = new THREE.Mesh(coreBeamGeometry, coreMaterial);
      coreMesh.scale.set(1, 1, BEAM_LENGTH);
      group.add(coreMesh);
      coreMaterials.push(coreMaterial);

      const emitterTipMaterial = createEmitterTipMaterial();
      const emitterTipMesh = new THREE.Mesh(emitterTipGeometry, emitterTipMaterial);
      group.add(emitterTipMesh);
      emitterTipMaterials.push(emitterTipMaterial);

      const emitterLensMaterial = createEmitterLensMaterial();
      const emitterLensMesh = new THREE.Mesh(emitterLensGeometry, emitterLensMaterial);
      emitterLensMesh.position.set(0, 0, 0.02);
      group.add(emitterLensMesh);
      emitterLensMaterials.push(emitterLensMaterial);

      scene.add(group);
      beamGroups.push(group);

      const floorSpotMaterial = createFloorSpotMaterial();
      const floorSpotMesh = new THREE.Mesh(floorSpotGeometry, floorSpotMaterial);
      floorSpotMesh.visible = false;
      scene.add(floorSpotMesh);
      floorSpots.push(floorSpotMesh);
      floorSpotMaterials.push(floorSpotMaterial);
    }

    const resize = () => {
      const width = Math.max(1, host.clientWidth);
      const height = Math.max(1, host.clientHeight);
      renderer.setSize(width, height, false);
      camera.aspect = width / height;
      camera.updateProjectionMatrix();
    };
    const observer = new ResizeObserver(resize);
    observer.observe(host);
    resize();

    const pointer = { id: -1, x: 0, y: 0 };
    const onPointerDown = (event: PointerEvent) => {
      if (event.button !== 0) return;
      pointer.id = event.pointerId;
      pointer.x = event.clientX;
      pointer.y = event.clientY;
      canvas.setPointerCapture(event.pointerId);
    };
    const onPointerMove = (event: PointerEvent) => {
      if (pointer.id !== event.pointerId) return;
      const state = cameraRef.current;
      state.yaw -= (event.clientX - pointer.x) * 0.004;
      state.pitch = THREE.MathUtils.clamp(state.pitch + (event.clientY - pointer.y) * 0.004, -0.55, 1.2);
      pointer.x = event.clientX;
      pointer.y = event.clientY;
      setActivePreset(null);
    };
    const onPointerUp = (event: PointerEvent) => {
      if (pointer.id !== event.pointerId) return;
      pointer.id = -1;
      if (canvas.hasPointerCapture(event.pointerId)) canvas.releasePointerCapture(event.pointerId);
    };
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      cameraRef.current.radius = THREE.MathUtils.clamp(cameraRef.current.radius + event.deltaY * 0.01, 10, 32);
      setActivePreset(null);
    };
    let contextLost = false;
    const onContextLost = (event: Event) => {
      event.preventDefault();
      contextLost = true;
      setRendererError("Preview terhenti. Buka ulang aplikasi jika tampilan tidak kembali.");
    };
    const onContextRestored = () => {
      contextLost = false;
      setRendererError(null);
      resize();
    };
    canvas.addEventListener("pointerdown", onPointerDown);
    canvas.addEventListener("pointermove", onPointerMove);
    canvas.addEventListener("pointerup", onPointerUp);
    canvas.addEventListener("pointercancel", onPointerUp);
    canvas.addEventListener("wheel", onWheel, { passive: false });
    canvas.addEventListener("webglcontextlost", onContextLost);
    canvas.addEventListener("webglcontextrestored", onContextRestored);

    const direction = new THREE.Vector3();
    let animationFrame = 0;
    const render = () => {
      animationFrame = requestAnimationFrame(render);
      if (contextLost || pausedRef.current || document.hidden) return;
      const state = cameraRef.current;
      camera.position.set(
        target.x + Math.sin(state.yaw) * Math.cos(state.pitch) * state.radius,
        target.y + Math.sin(state.pitch) * state.radius,
        target.z + Math.cos(state.yaw) * Math.cos(state.pitch) * state.radius,
      );
      camera.lookAt(target);
      for (let index = 0; index < beamGroups.length; index += 1) {
        const fixture = fixturesRef.current[index];
        const visible = Boolean(
          fixture && isStageFixtureLit(fixture.slot, fixture.dimmer),
        );
        beamGroups[index].visible = visible;
        if (!fixture || !visible) {
          floorSpots[index].visible = false;
          continue;
        }
        const dirTuple = beamDirection(fixture.pan, fixture.tilt);
        direction.set(dirTuple[0], dirTuple[1], dirTuple[2]);
        beamGroups[index].quaternion.setFromUnitVectors(FRONT, direction);
        const level = THREE.MathUtils.clamp(fixture.dimmer, 0, 1);

        coreMaterials[index].uniforms.beamColor.value.setRGB(...fixture.color);
        coreMaterials[index].uniforms.level.value = level;
        outerMaterials[index].uniforms.beamColor.value.setRGB(...fixture.color);
        outerMaterials[index].uniforms.level.value = level;
        emitterTipMaterials[index].uniforms.beamColor.value.setRGB(...fixture.color);
        emitterTipMaterials[index].uniforms.level.value = level;
        emitterLensMaterials[index].uniforms.beamColor.value.setRGB(...fixture.color);
        emitterLensMaterials[index].uniforms.level.value = level;

        const spot = projectBeamFloorSpot(fixtureOrigins[index], dirTuple);
        if (spot) {
          const spotMesh = floorSpots[index];
          spotMesh.visible = true;
          spotMesh.position.set(spot.x, STAGE_FLOOR_Y + 0.004, spot.z);
          spotMesh.rotation.set(0, spot.yaw, 0);
          spotMesh.scale.set(spot.minorRadius, 1, spot.majorRadius);
          floorSpotMaterials[index].uniforms.spotColor.value.setRGB(...fixture.color);
          floorSpotMaterials[index].uniforms.level.value = level * spot.intensity * 0.42;
        } else {
          floorSpots[index].visible = false;
        }
      }
      renderer.render(scene, camera);
    };
    render();

    return () => {
      cancelAnimationFrame(animationFrame);
      observer.disconnect();
      canvas.removeEventListener("pointerdown", onPointerDown);
      canvas.removeEventListener("pointermove", onPointerMove);
      canvas.removeEventListener("pointerup", onPointerUp);
      canvas.removeEventListener("pointercancel", onPointerUp);
      canvas.removeEventListener("wheel", onWheel);
      canvas.removeEventListener("webglcontextlost", onContextLost);
      canvas.removeEventListener("webglcontextrestored", onContextRestored);
      coreMaterials.forEach((material) => material.dispose());
      outerMaterials.forEach((material) => material.dispose());
      emitterTipMaterials.forEach((material) => material.dispose());
      emitterLensMaterials.forEach((material) => material.dispose());
      floorSpotMaterials.forEach((material) => material.dispose());
      coreBeamGeometry.dispose();
      outerBeamGeometry.dispose();
      emitterTipGeometry.dispose();
      emitterLensGeometry.dispose();
      floorSpotGeometry.dispose();
      renderer.dispose();
    };
  }, []);

  return (
    <section className="stage-panel" aria-label="Panggung simulator">
      <div className="stage-surface" ref={hostRef}>
        <canvas ref={canvasRef} className="stage-canvas" aria-label="Preview beam lighting" />
      </div>
      <details
        className="stage-view-menu"
        open={cameraMenuOpen}
        onToggle={(event) => setCameraMenuOpen(event.currentTarget.open)}
        onKeyDown={(event) => {
          if (event.key === "Escape" && cameraMenuOpen) {
            event.preventDefault();
            event.stopPropagation();
            setCameraMenuOpen(false);
          }
        }}
      >
        <summary>Tampilan</summary>
        <div className="stage-view-options" role="group" aria-label="Kontrol kamera panggung">
          <button
            type="button"
            className="stage-camera-btn"
            aria-pressed={activePreset === "front"}
            onClick={() => applyCameraPreset("front")}
          >
            Depan
          </button>
          <button
            type="button"
            className="stage-camera-btn"
            aria-pressed={activePreset === "side"}
            onClick={() => applyCameraPreset("side")}
          >
            Samping
          </button>
          <button
            type="button"
            className="stage-camera-btn"
            aria-pressed={activePreset === "top"}
            onClick={() => applyCameraPreset("top")}
          >
            Atas
          </button>
          <button
            type="button"
            className="stage-camera-btn"
            aria-pressed={isPaused}
            aria-label="Jeda atau lanjutkan preview"
            onClick={handleTogglePause}
          >
            {isPaused ? "Lanjut" : "Jeda"}
          </button>
        </div>
      </details>
      {blackout || isPaused ? (
        <div className={`stage-state-flag${blackout ? " stage-state-blackout" : ""}`}>
          {blackout ? "BLACK OUT" : ""}{blackout && isPaused ? " / " : ""}
          {isPaused ? `Preview dijeda${armed ? ". Art-Net tetap mengirim." : ""}` : ""}
        </div>
      ) : null}
      {rendererError ? <p className="stage-render-error" role="alert">{rendererError}</p> : null}
    </section>
  );
}
