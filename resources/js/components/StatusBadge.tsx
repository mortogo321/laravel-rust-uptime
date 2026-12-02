import { Badge, type BadgeColor } from '@fluxui-dev/react';

import type { Monitor, MonitorStatus } from '@/types/models';

const badges = {
    pending: { color: 'zinc', label: 'Pending' },
    up: { color: 'green', label: 'Up' },
    down: { color: 'red', label: 'Down' },
    paused: { color: 'zinc', label: 'Paused' },
} satisfies Record<MonitorStatus | 'paused', { color: BadgeColor; label: string }>;

export function StatusBadge({ monitor }: { monitor: Pick<Monitor, 'status' | 'paused_at'> }) {
    const { color, label } = badges[monitor.paused_at ? 'paused' : monitor.status];

    return (
        <Badge color={color} size="sm">
            {label}
        </Badge>
    );
}
