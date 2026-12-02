import { Badge, Button, Callout, Heading, Link, Table, Text } from '@fluxui-dev/react';
import { ArrowPathIcon, BellAlertIcon, PauseIcon, PencilSquareIcon, PlayIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';

import { Stat } from '@/components/Stat';
import { StatusBadge } from '@/components/StatusBadge';
import { TimeAgo } from '@/components/TimeAgo';
import AppLayout from '@/layouts/AppLayout';
import type { Check, Incident, MonitorWithOpenIncident } from '@/types/models';

interface Props {
    monitor: MonitorWithOpenIncident;
    checks: Check[];
    incidents: Incident[];
}

export default function Show({ monitor, checks, incidents }: Props) {
    return (
        <AppLayout>
            <Head title={monitor.name} />

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <div className="flex items-center gap-3">
                        <Heading size="xl" level={1}>
                            {monitor.name}
                        </Heading>
                        <StatusBadge monitor={monitor} />
                    </div>
                    <Link href={monitor.url} external variant="subtle" className="mt-1 block text-sm break-all">
                        {monitor.url}
                    </Link>
                </div>

                <div className="flex flex-wrap gap-2">
                    {monitor.paused_at ? (
                        <Button href={`/monitors/${monitor.id}/pause`} method="delete" size="sm" icon={PlayIcon}>
                            Resume
                        </Button>
                    ) : (
                        <>
                            <Button
                                href={`/monitors/${monitor.id}/checks`}
                                method="post"
                                size="sm"
                                icon={ArrowPathIcon}
                            >
                                Check now
                            </Button>
                            <Button href={`/monitors/${monitor.id}/pause`} method="post" size="sm" icon={PauseIcon}>
                                Pause
                            </Button>
                        </>
                    )}
                    <Button href={`/monitors/${monitor.id}/edit`} size="sm" icon={PencilSquareIcon}>
                        Edit
                    </Button>
                </div>
            </div>

            {monitor.open_incident && <OpenIncident incident={monitor.open_incident} />}

            <Summary checks={checks} lastCheckedAt={monitor.last_checked_at} />

            <Heading size="lg" level={2} className="mt-10 mb-4">
                Recent checks
            </Heading>
            <CheckHistory checks={checks} />

            <Heading size="lg" level={2} className="mt-10 mb-4">
                Incidents
            </Heading>
            <IncidentHistory incidents={incidents} />
        </AppLayout>
    );
}

function OpenIncident({ incident }: { incident: Incident }) {
    return (
        <Callout
            variant={incident.acknowledged_at ? 'warning' : 'danger'}
            icon={BellAlertIcon}
            className="mt-6"
            heading={incident.acknowledged_at ? 'Incident acknowledged' : 'Incident open'}
            text={
                <>
                    {incident.cause}, opened <TimeAgo value={incident.created_at} />
                    {incident.escalation_level > 0 && `, escalated to level ${incident.escalation_level}`}.
                </>
            }
            actions={
                incident.acknowledged_at ? undefined : (
                    <Button href={`/incidents/${incident.id}/acknowledgement`} method="post" size="sm">
                        Acknowledge
                    </Button>
                )
            }
        />
    );
}

function Summary({ checks, lastCheckedAt }: { checks: Check[]; lastCheckedAt: string | null }) {
    const up = checks.filter((check) => check.is_up).length;
    const timings = checks.flatMap((check) => (check.response_ms === null ? [] : [check.response_ms]));
    const average = timings.length > 0 ? Math.round(timings.reduce((sum, ms) => sum + ms, 0) / timings.length) : null;

    return (
        <div className="mt-6 grid gap-4 sm:grid-cols-3">
            <Stat
                label={`Uptime, last ${checks.length} checks`}
                value={checks.length > 0 ? `${((up / checks.length) * 100).toFixed(1)}%` : '—'}
            />
            <Stat label="Average response" value={average === null ? '—' : `${average} ms`} />
            <Stat label="Last checked" value={lastCheckedAt ? <TimeAgo value={lastCheckedAt} /> : 'Never'} />
        </div>
    );
}

function CheckHistory({ checks }: { checks: Check[] }) {
    if (checks.length === 0) {
        return <Text>No checks yet. The first one runs within a few seconds.</Text>;
    }

    return (
        <>
            <div role="img" aria-label="Recent checks, oldest first" className="flex h-10 gap-0.5">
                {[...checks].reverse().map((check) => (
                    <div
                        key={check.id}
                        title={`${new Date(check.created_at).toLocaleString()}: ${outcome(check)}`}
                        className={`flex-1 rounded-sm ${check.is_up ? 'bg-emerald-500' : 'bg-red-500'}`}
                    />
                ))}
            </div>

            <Table className="mt-4">
                <Table.Columns>
                    <Table.Column>Checked</Table.Column>
                    <Table.Column>Result</Table.Column>
                    <Table.Column align="end">Response</Table.Column>
                </Table.Columns>
                <Table.Rows>
                    {checks.slice(0, 10).map((check) => (
                        <Table.Row key={check.id}>
                            <Table.Cell>{new Date(check.created_at).toLocaleString()}</Table.Cell>
                            <Table.Cell>
                                <Badge color={check.is_up ? 'green' : 'red'} size="sm" className="me-2">
                                    {check.is_up ? 'Up' : 'Down'}
                                </Badge>
                                {outcome(check)}
                            </Table.Cell>
                            <Table.Cell align="end">
                                {check.response_ms === null ? '—' : `${check.response_ms} ms`}
                            </Table.Cell>
                        </Table.Row>
                    ))}
                </Table.Rows>
            </Table>
        </>
    );
}

function IncidentHistory({ incidents }: { incidents: Incident[] }) {
    if (incidents.length === 0) {
        return <Text>No incidents so far.</Text>;
    }

    return (
        <Table>
            <Table.Columns>
                <Table.Column>Opened</Table.Column>
                <Table.Column>Cause</Table.Column>
                <Table.Column>Escalation</Table.Column>
                <Table.Column>Acknowledged</Table.Column>
                <Table.Column>Resolved</Table.Column>
            </Table.Columns>
            <Table.Rows>
                {incidents.map((incident) => (
                    <Table.Row key={incident.id}>
                        <Table.Cell>
                            <TimeAgo value={incident.created_at} />
                        </Table.Cell>
                        <Table.Cell variant="strong">{incident.cause}</Table.Cell>
                        <Table.Cell>
                            {incident.escalation_level > 0 ? `Level ${incident.escalation_level}` : 'Owner only'}
                        </Table.Cell>
                        <Table.Cell>
                            {incident.acknowledged_at ? <TimeAgo value={incident.acknowledged_at} /> : '—'}
                        </Table.Cell>
                        <Table.Cell>
                            {incident.resolved_at ? (
                                <TimeAgo value={incident.resolved_at} />
                            ) : (
                                <Badge color="red" size="sm">
                                    Ongoing
                                </Badge>
                            )}
                        </Table.Cell>
                    </Table.Row>
                ))}
            </Table.Rows>
        </Table>
    );
}

function outcome(check: Check): string {
    return check.error ?? (check.status_code === null ? 'No response' : `HTTP ${check.status_code}`);
}
