import { Link, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';
import { routes } from '@/lib/routes';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { props, flash } = usePage();
    const [message, setMessage] = useState<string | null>(null);

    useEffect(() => {
        if (!flash.success) {
            return;
        }

        setMessage(flash.success);
        const timeout = setTimeout(() => setMessage(null), 4000);

        return () => clearTimeout(timeout);
    }, [flash]);

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900 dark:bg-stone-950 dark:text-stone-100">
            <header className="border-b border-stone-200 bg-white dark:border-stone-800 dark:bg-stone-900">
                <div className="mx-auto flex max-w-3xl items-center justify-between px-4 py-4">
                    <Link href={routes.index()} className="flex items-center gap-2 font-semibold">
                        <span className="flex size-7 items-center justify-center rounded-md bg-red-500 text-sm text-white">
                            ↗
                        </span>
                        {props.name}
                    </Link>
                </div>
            </header>

            <main className="mx-auto max-w-3xl px-4 py-8">{children}</main>

            {message && (
                <div
                    role="status"
                    className="fixed right-4 bottom-4 rounded-lg bg-stone-900 px-4 py-3 text-sm text-white shadow-lg dark:bg-white dark:text-stone-900"
                >
                    {message}
                </div>
            )}
        </div>
    );
}
