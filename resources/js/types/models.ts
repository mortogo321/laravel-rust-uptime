export type MonitorStatus = 'pending' | 'up' | 'down';

export interface Monitor {
    id: number;
    user_id: number;
    name: string;
    url: string;
    interval_seconds: number;
    timeout_seconds: number;
    failure_threshold: number;
    escalation_email: string | null;
    escalate_after_minutes: number;
    status: MonitorStatus;
    consecutive_failures: number;
    last_response_ms: number | null;
    last_checked_at: string | null;
    next_check_at: string;
    paused_at: string | null;
    created_at: string;
    updated_at: string;
}

/** A monitor loaded `with(Monitor::open_incident)`. */
export interface MonitorWithOpenIncident extends Monitor {
    open_incident: Incident | null;
}

export interface Check {
    id: number;
    monitor_id: number;
    is_up: boolean;
    status_code: number | null;
    response_ms: number | null;
    error: string | null;
    created_at: string;
    updated_at: string;
}

export interface Incident {
    id: number;
    monitor_id: number;
    cause: string;
    escalation_level: number;
    acknowledged_at: string | null;
    resolved_at: string | null;
    created_at: string;
    updated_at: string;
}
