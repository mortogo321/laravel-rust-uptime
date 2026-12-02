import { Input } from '@fluxui-dev/react';

import type { Monitor } from '@/types/models';

type MonitorSettings = Pick<
    Monitor,
    | 'name'
    | 'url'
    | 'interval_seconds'
    | 'timeout_seconds'
    | 'failure_threshold'
    | 'escalation_email'
    | 'escalate_after_minutes'
>;

// Mirrors the column defaults in the monitors migration.
const defaults: MonitorSettings = {
    name: '',
    url: '',
    interval_seconds: 60,
    timeout_seconds: 10,
    failure_threshold: 2,
    escalation_email: null,
    escalate_after_minutes: 15,
};

export function MonitorFields({ monitor = defaults }: { monitor?: MonitorSettings }) {
    return (
        <>
            <Input
                name="name"
                label="Name"
                placeholder="Marketing site"
                defaultValue={monitor.name}
                required
                autoFocus
            />

            <Input
                name="url"
                type="url"
                label="URL"
                placeholder="https://example.com/health"
                defaultValue={monitor.url}
                required
            />

            <div className="grid gap-6 sm:grid-cols-3">
                <Input
                    name="interval_seconds"
                    type="number"
                    label="Check every (seconds)"
                    min={30}
                    max={86400}
                    defaultValue={monitor.interval_seconds}
                    required
                />
                <Input
                    name="timeout_seconds"
                    type="number"
                    label="Timeout (seconds)"
                    min={1}
                    max={30}
                    defaultValue={monitor.timeout_seconds}
                    required
                />
                <Input
                    name="failure_threshold"
                    type="number"
                    label="Failures before incident"
                    min={1}
                    max={10}
                    defaultValue={monitor.failure_threshold}
                    required
                />
            </div>

            <div className="grid gap-6 sm:grid-cols-2">
                <Input
                    name="escalation_email"
                    type="email"
                    label="Escalation email"
                    description="Paged when an incident stays unacknowledged. Leave blank to keep paging you."
                    placeholder="oncall@example.com"
                    defaultValue={monitor.escalation_email ?? ''}
                />
                <Input
                    name="escalate_after_minutes"
                    type="number"
                    label="Escalate after (minutes)"
                    description="Up to three rounds before escalation stops."
                    min={1}
                    max={1440}
                    defaultValue={monitor.escalate_after_minutes}
                    required
                />
            </div>
        </>
    );
}
