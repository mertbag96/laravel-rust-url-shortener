import { Form, Head, Link } from '@inertiajs/react';
import FieldError from '@/components/field-error';
import { cardClass, inputClass, labelClass, primaryButtonClass } from '@/components/ui';
import AppLayout from '@/layouts/app-layout';
import { stripProtocol } from '@/lib/format';
import { routes } from '@/lib/routes';
import type { EditableLink } from '@/types';

export default function Edit({ link }: { link: EditableLink }) {
    return (
        <AppLayout>
            <Head title={`Edit /${link.slug}`} />

            <Link
                href={routes.index()}
                className="text-sm text-stone-500 hover:text-stone-900 dark:hover:text-stone-100"
            >
                ← Back to links
            </Link>

            <section className={`${cardClass} mt-4`}>
                <h1 className="text-lg font-semibold">Edit link</h1>
                <p className="mt-1 mb-6 text-sm text-stone-500">{stripProtocol(link.short_url)}</p>

                <Form action={routes.update(link.id)} method="put" className="space-y-4">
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
                                    defaultValue={link.url}
                                    className={inputClass}
                                />
                                <FieldError message={errors.url} />
                            </div>

                            <div>
                                <label htmlFor="slug" className={labelClass}>
                                    Slug
                                </label>
                                <input id="slug" name="slug" required defaultValue={link.slug} className={inputClass} />
                                <FieldError message={errors.slug} />
                            </div>

                            <div className="flex items-center gap-3">
                                <button type="submit" disabled={processing} className={primaryButtonClass}>
                                    {processing ? 'Saving…' : 'Save changes'}
                                </button>
                                <Link
                                    href={routes.index()}
                                    className="text-sm text-stone-500 hover:text-stone-900 dark:hover:text-stone-100"
                                >
                                    Cancel
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </section>
        </AppLayout>
    );
}
