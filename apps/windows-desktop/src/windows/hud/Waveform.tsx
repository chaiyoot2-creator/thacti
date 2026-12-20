interface WaveformProps {
  levels: number[];
  active: boolean;
}

export function Waveform({ levels, active }: WaveformProps) {
  return (
    <div className="flex h-6 items-center gap-1" aria-hidden="true">
      {levels.map((level, idx) => {
        const pct = active ? Math.max(20, Math.min(100, Math.round(level * 100))) : 20;
        return (
          <span
            key={idx}
            style={{ height: `${pct}%` }}
            className={`w-1 rounded-full transition-all duration-75 ${
              active ? "bg-rose-400" : "bg-sky-400/70"
            }`}
          />
        );
      })}
    </div>
  );
}
