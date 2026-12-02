import { Form, Head, Link, router } from '@inertiajs/react';
import CopyButton from '@/components/copy-button';
import FieldError from '@/components/field-error';
import Pagination from '@/components/pagination';
import { cardClass, inputClass, labelClass, primaryButtonClass } from '@/components/ui';
import AppLayout from '@/layouts/app-layout';
import { formatDate, stripProtocol } from '@/lib/format';
import { routes } from '@/lib/routes';
import type { LinkItem, PaginatedLinks } from '@/types';

export default function Index({ links }: { links: PaginatedLinks }) {
    return (
        <AppLayout>
            <Head title="Links" />

            <section className={cardClass}>
                <h1 className="mb-4 text-lg font-semibold">Shorten a URL</h1>

                <Form
                    action={routes.store()}
                    method="post"
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="url" className={labelClass}>
                                    Long URL
                                </label>
                                <input
                                    id="url"
                                    name="url"
                                    type="url"
                                    required
                                    placeholder="https://example.com/a/very/long/path"
                                    className={inputClass}
                                />
                                <FieldError message={errors.url} />
                            </div>

                            <div>
                                <label htmlFor="slug" className={labelClass}>
                                    Custom slug <span className="font-normal text-stone-500">(optional)</span>
                                </label>
                                <div className="flex items-center rounded-md border border-stone-300 bg-stone-50 pl-3 text-sm text-stone-500 focus-within:border-red-500 focus-within:ring-2 focus-within:ring-red-500/20 dark:border-stone-700 dark:bg-stone-900">
                                    <span className="shrink-0 whitespace-nowrap">{window.location.host}/</span>
                                    <input
                                        id="slug"
                                        name="slug"
                                        placeholder="my-link"
                                        className="block w-full rounded-r-md bg-white px-2 py-2 text-stone-900 outline-none dark:bg-stone-950 dark:text-stone-100"
                                    />
                                </div>
                                <FieldError message={errors.slug} />
                            </div>

                            <button type="submit" disabled={processing} className={primaryButtonClass}>
                                {processing ? 'Shortening…' : 'Shorten'}
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="mt-8 space-y-4">
                <div className="flex items-baseline justify-between">
                    <h2 className="text-lg font-semibold">Your links</h2>
                    <span className="text-sm text-stone-500">{links.total} total</span>
                </div>

                {links.data.length === 0 ? (
                    <p className="rounded-xl border border-dashed border-stone-300 p-8 text-center text-sm text-stone-500 dark:border-stone-700">
                        No links yet. Shorten your first URL above.
                    </p>
                ) : (
                    <ul className="divide-y divide-stone-200 rounded-xl border border-stone-200 bg-white dark:divide-stone-800 dark:border-stone-800 dark:bg-stone-900">
                        {links.data.map((link) => (
                            <LinkRow key={link.id} link={link} />
                        ))}
                    </ul>
                )}

                <Pagination links={links} />
            </section>
        </AppLayout>
    );
}

function LinkRow({ link }: { link: LinkItem }) {
    const destroy = () => {
        if (confirm(`Delete /${link.slug}? Its click history is deleted too.`)) {
            router.delete(routes.destroy(link.id), { preserveScroll: true });
        }
    };

    return (
        <li className="flex flex-col gap-3 p-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="min-w-0">
                <div className="flex items-center gap-2">
                    <a
                        href={link.short_url}
                        target="_blank"
                        rel="noreferrer"
                        className="font-medium text-red-600 hover:underline dark:text-red-400"
                    >
                        {stripProtocol(link.short_url)}
                    </a>
                    <CopyButton text={link.short_url} />
                </div>
                <p className="mt-1 truncate text-sm text-stone-500" title={link.url}>
                    {link.url}
                </p>
                <p className="mt-1 text-xs text-stone-400">
                    {link.clicks_count} {link.clicks_count === 1 ? 'click' : 'clicks'} · created{' '}
                    {formatDate(link.created_at)}
                </p>
            </div>

            <div className="flex shrink-0 gap-2 text-sm">
                <Link
                    href={routes.stats(link.id)}
                    className="rounded-md px-2 py-1 hover:bg-stone-100 dark:hover:bg-stone-800"
                >
                    Stats
                </Link>
                <Link
                    href={routes.edit(link.id)}
                    className="rounded-md px-2 py-1 hover:bg-stone-100 dark:hover:bg-stone-800"
                >
                    Edit
                </Link>
                <button
                    type="button"
                    onClick={destroy}
                    className="rounded-md px-2 py-1 text-red-600 hover:bg-red-50 dark:text-red-400 dark:hover:bg-red-950"
                >
                    Delete
                </button>
            </div>
        </li>
    );
}
