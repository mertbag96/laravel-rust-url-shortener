import { Head, Link } from '@inertiajs/react';
import CopyButton from '@/components/copy-button';
import { cardClass } from '@/components/ui';
import AppLayout from '@/layouts/app-layout';
import { formatDate, formatDay, stripProtocol } from '@/lib/format';
import { routes } from '@/lib/routes';
import type { DailyClicks, LinkItem, ReferrerClicks } from '@/types';

type Props = {
    link: LinkItem;
    daily: DailyClicks[];
    top_referrers: ReferrerClicks[];
};

export default function Stats({ link, daily, top_referrers }: Props) {
    const lastSevenDays = daily.reduce((sum, day) => sum + day.clicks, 0);
    const maxDaily = Math.max(1, ...daily.map((day) => day.clicks));
    const maxReferrer = Math.max(1, ...top_referrers.map((r) => r.clicks));

    return (
        <AppLayout>
            <Head title={`Stats for /${link.slug}`} />

            <Link
                href={routes.index()}
                className="text-sm text-stone-500 hover:text-stone-900 dark:hover:text-stone-100"
            >
                ← Back to links
            </Link>

            <section className={`${cardClass} mt-4`}>
                <div className="flex items-center gap-2">
                    <h1 className="text-lg font-semibold">{stripProtocol(link.short_url)}</h1>
                    <CopyButton text={link.short_url} />
                </div>
                <p className="mt-1 truncate text-sm text-stone-500" title={link.url}>
                    → {link.url}
                </p>
                <p className="mt-1 text-xs text-stone-400">Created {formatDate(link.created_at)}</p>

                <dl className="mt-6 grid grid-cols-2 gap-4">
                    <Stat label="Total clicks" value={link.clicks_count} />
                    <Stat label="Last 7 days" value={lastSevenDays} />
                </dl>
            </section>

            <section className={`${cardClass} mt-6`}>
                <h2 className="mb-6 font-semibold">Clicks per day</h2>
                <div className="flex h-48 items-end gap-2">
                    {daily.map((day) => (
                        <div
                            key={day.date}
                            className="flex h-full flex-1 flex-col items-center justify-end gap-2"
                            title={`${day.date}: ${day.clicks}`}
                        >
                            <span className="text-xs text-stone-500">{day.clicks}</span>
                            <div
                                className="w-full rounded-t-md bg-red-500"
                                style={{
                                    height: `${(day.clicks / maxDaily) * 100}%`,
                                    minHeight: day.clicks > 0 ? 4 : 1,
                                }}
                            />
                            <span className="text-xs text-stone-500">{formatDay(day.date)}</span>
                        </div>
                    ))}
                </div>
            </section>

            <section className={`${cardClass} mt-6`}>
                <h2 className="mb-4 font-semibold">Top referrers</h2>
                {top_referrers.length === 0 ? (
                    <p className="text-sm text-stone-500">No clicks yet.</p>
                ) : (
                    <ul className="space-y-3">
                        {top_referrers.map((referrer) => (
                            <li key={referrer.host ?? 'direct'} className="text-sm">
                                <div className="mb-1 flex justify-between">
                                    <span>{referrer.host ?? 'Direct / unknown'}</span>
                                    <span className="text-stone-500">{referrer.clicks}</span>
                                </div>
                                <div className="h-2 rounded-full bg-stone-100 dark:bg-stone-800">
                                    <div
                                        className="h-2 rounded-full bg-red-500"
                                        style={{
                                            width: `${(referrer.clicks / maxReferrer) * 100}%`,
                                        }}
                                    />
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}

function Stat({ label, value }: { label: string; value: number }) {
    return (
        <div className="rounded-lg bg-stone-50 p-4 dark:bg-stone-950">
            <dt className="text-sm text-stone-500">{label}</dt>
            <dd className="mt-1 text-2xl font-semibold">{value}</dd>
        </div>
    );
}
