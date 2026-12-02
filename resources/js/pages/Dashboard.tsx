import { Badge, Button, Callout, Heading, Link, Table, Text } from '@fluxui-dev/react';
import { PlusIcon, ShieldCheckIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';

import { Stat } from '@/components/Stat';
import { TimeAgo } from '@/components/TimeAgo';
import AppLayout from '@/layouts/AppLayout';
import type { Incident, Monitor } from '@/types/models';

interface Stats {
    total: number;
    up: number;
    down: number;
    paused: number;
}

interface IncidentWithMonitor extends Incident {
    monitor: Monitor;
}

export default function Dashboard({ stats, incidents }: { stats: Stats; incidents: IncidentWithMonitor[] }) {
    return (
        <AppLayout>
            <Head title="Dashboard" />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading size="xl" level={1}>
                    Dashboard
                </Heading>
                <Button href="/monitors/create" variant="primary" icon={PlusIcon}>
                    New monitor
                </Button>
            </div>

            <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                <Stat label="Monitors" value={stats.total} />
                <Stat label="Up" value={stats.up} className="text-emerald-600 dark:text-emerald-400" />
                <Stat
                    label="Down"
                    value={stats.down}
                    className={stats.down > 0 ? 'text-red-600 dark:text-red-400' : undefined}
                />
                <Stat label="Paused" value={stats.paused} />
            </div>

            <Heading size="lg" level={2} className="mt-10 mb-4">
                Open incidents
            </Heading>

            {incidents.length > 0 ? (
                <OpenIncidents incidents={incidents} />
            ) : stats.total > 0 ? (
                <Callout variant="success" icon={ShieldCheckIcon} heading="No open incidents" />
            ) : (
                <Text>Add a monitor to start tracking uptime.</Text>
            )}
        </AppLayout>
    );
}

function OpenIncidents({ incidents }: { incidents: IncidentWithMonitor[] }) {
    return (
        <Table>
            <Table.Columns>
                <Table.Column>Monitor</Table.Column>
                <Table.Column>Cause</Table.Column>
                <Table.Column>Opened</Table.Column>
                <Table.Column>Escalation</Table.Column>
                <Table.Column align="end" />
            </Table.Columns>
            <Table.Rows>
                {incidents.map((incident) => (
                    <Table.Row key={incident.id}>
                        <Table.Cell variant="strong">
                            <Link href={`/monitors/${incident.monitor.id}`}>{incident.monitor.name}</Link>
                        </Table.Cell>
                        <Table.Cell>{incident.cause}</Table.Cell>
                        <Table.Cell>
                            <TimeAgo value={incident.created_at} />
                        </Table.Cell>
                        <Table.Cell>
                            {incident.escalation_level > 0 ? `Level ${incident.escalation_level}` : 'Owner only'}
                        </Table.Cell>
                        <Table.Cell align="end">
                            {incident.acknowledged_at ? (
                                <Badge color="amber" size="sm">
                                    Acknowledged
                                </Badge>
                            ) : (
                                <Button
                                    href={`/incidents/${incident.id}/acknowledgement`}
                                    method="post"
                                    size="sm"
                                    variant="primary"
                                >
                                    Acknowledge
                                </Button>
                            )}
                        </Table.Cell>
                    </Table.Row>
                ))}
            </Table.Rows>
        </Table>
    );
}
