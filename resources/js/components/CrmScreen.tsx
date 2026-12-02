import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export const field = 'rounded border border-slate-400 px-3 py-2';
export const button = 'w-fit rounded bg-slate-900 px-3 py-2 text-white disabled:opacity-50';

export function FormErrors({ errors }: { errors: Record<string, string> }) {
    return Object.entries(errors).map(([name, message]) => (
        <p key={name} role="alert" className="text-red-700">
            {message}
        </p>
    ));
}

export function CrmScreen({ title, children }: { title: string; children: ReactNode }) {
    return (
        <main className="mx-auto grid max-w-4xl gap-6 p-6 text-slate-900">
            <Head title={title + ' | Harbour CRM'} />
            <Link href="/crm" className="w-fit underline">
                Workspace
            </Link>
            <h1 className="text-3xl font-bold">{title}</h1>
            {children}
        </main>
    );
}
