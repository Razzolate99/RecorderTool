import type { EncoderKind } from "../hooks/useGameEvents";

const ENCODER_LABEL: Record<EncoderKind, string> = {
  nvenc: "NVIDIA NVENC (hardware)",
  amf: "AMD AMF (hardware)",
  qsv: "Intel Quick Sync (hardware)",
  softwareX264: "Software (libx264)",
};

interface SettingsProps {
  encoder: EncoderKind | null;
}

export default function Settings({ encoder }: SettingsProps) {
  return (
    <div>
      <h1 className="mb-1 text-xl font-semibold text-neutral-100">
        Settings
      </h1>
      <p className="mb-6 text-sm text-neutral-500">
        Recording quality, hotkeys, and storage preferences will be
        configurable here.
      </p>

      <div className="max-w-md rounded-lg border border-neutral-800 bg-neutral-900 p-4">
        <h2 className="mb-3 text-sm font-semibold text-neutral-300">
          Recording
        </h2>
        <dl className="space-y-2 text-sm">
          <div className="flex items-center justify-between">
            <dt className="text-neutral-500">Video encoder</dt>
            <dd className="text-neutral-200">
              {encoder ? ENCODER_LABEL[encoder] : "Detecting…"}
            </dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-neutral-500">Resolution</dt>
            <dd className="text-neutral-200">1920×1080</dd>
          </div>
          <div className="flex items-center justify-between">
            <dt className="text-neutral-500">Frame rate</dt>
            <dd className="text-neutral-200">60 FPS</dd>
          </div>
        </dl>
      </div>
    </div>
  );
}
