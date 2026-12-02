import { useEffect, useState } from 'react';

const units = [
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
] as const;

const format = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });

export function TimeAgo({ value }: { value: string }) {
    const now = useNow();
    const date = new Date(value);
    // Clamped so a server clock running slightly ahead of the browser never reads as "in 2 seconds".
    const seconds = Math.min(0, Math.round((date.getTime() - now) / 1000));
    const [unit, size] = units.find(([, size]) => -seconds >= size) ?? (['second', 1] as const);

    return (
        <time dateTime={value} title={date.toLocaleString()}>
            {format.format(Math.round(seconds / size), unit)}
        </time>
    );
}

function useNow(): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = window.setInterval(() => setNow(Date.now()), 15_000);

        return () => window.clearInterval(timer);
    }, []);

    return now;
}
