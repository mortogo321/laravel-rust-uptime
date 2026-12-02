import { Badge, Button, Card, Heading, Link, Table, Text } from '@fluxui-dev/react';
import { PlusIcon, SignalIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';

import { StatusBadge } from '@/components/StatusBadge';
import { TimeAgo } from '@/components/TimeAgo';
import AppLayout from '@/layouts/AppLayout';
import type { MonitorWithOpenIncident } from '@/types/models';

export default function Index({ monitors }: { monitors: MonitorWithOpenIncident[] }) {
    return (
        <AppLayout>
            <Head title="Monitors" />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <Heading size="xl" level={1}>
                    Monitors
                </Heading>
                <Button href="/monitors/create" variant="primary" icon={PlusIcon}>
                    New monitor
                </Button>
            </div>

            {monitors.length === 0 ? (
                <Card className="mt-6 flex flex-col items-center gap-2 py-12 text-center">
                    <SignalIcon className="size-8 text-zinc-400" />
                    <Heading>No monitors yet</Heading>
                    <Text>Add a URL and it will be checked on a schedule.</Text>
                </Card>
            ) : (
                <Table className="mt-6">
                    <Table.Columns>
                        <Table.Column>Monitor</Table.Column>
                        <Table.Column>Status</Table.Column>
                        <Table.Column>Incident</Table.Column>
                        <Table.Column align="end">Response</Table.Column>
                        <Table.Column align="end">Last checked</Table.Column>
                    </Table.Columns>
                    <Table.Rows>
                        {monitors.map((monitor) => (
                            <Table.Row key={monitor.id}>
                                <Table.Cell variant="strong" className="max-w-xs">
                                    <Link href={`/monitors/${monitor.id}`}>{monitor.name}</Link>
                                    <Text size="sm" className="truncate">
                                        {monitor.url}
                                    </Text>
                                </Table.Cell>
                                <Table.Cell>
                                    <StatusBadge monitor={monitor} />
                                </Table.Cell>
                                <Table.Cell>
                                    {monitor.open_incident ? (
                                        <Badge
                                            color={monitor.open_incident.acknowledged_at ? 'amber' : 'red'}
                                            size="sm"
                                        >
                                            {monitor.open_incident.acknowledged_at ? 'Acknowledged' : 'Open'}
                                        </Badge>
                                    ) : (
                                        '—'
                                    )}
                                </Table.Cell>
                                <Table.Cell align="end">
                                    {monitor.last_response_ms === null ? '—' : `${monitor.last_response_ms} ms`}
                                </Table.Cell>
                                <Table.Cell align="end">
                                    {monitor.last_checked_at ? <TimeAgo value={monitor.last_checked_at} /> : 'Never'}
                                </Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}
        </AppLayout>
    );
}
