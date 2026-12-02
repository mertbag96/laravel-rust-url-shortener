export function formatDate(iso: string): string {
    return new Date(iso).toLocaleDateString(undefined, {
        year: 'numeric',
        month: 'short',
        day: 'numeric',
    });
}

export function formatDay(date: string): string {
    return new Date(`${date}T00:00:00Z`).toLocaleDateString(undefined, {
        weekday: 'short',
        timeZone: 'UTC',
    });
}

export function stripProtocol(url: string): string {
    return url.replace(/^https?:\/\//, '');
}
