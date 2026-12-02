import { Form, Head, Link } from '@inertiajs/react';

export default function Dashboard({ workspace, can_edit }: { workspace: string; can_edit: boolean }) {
    return (
        <main className="mx-auto grid max-w-4xl gap-6 p-6 text-slate-900">
            <Head title="Workspace | Harbour CRM" />
            <div className="flex flex-wrap justify-between gap-3">
                <h1 className="text-3xl font-bold">{workspace}</h1>
                <Form action="/logout" method="post">
                    <button className="underline">Sign out</button>
                </Form>
            </div>
            <Link className="underline" href="/crm/deals">
                Deals
            </Link>
            <Link className="underline" href="/crm/tasks">
                Tasks
            </Link>
            <p>{can_edit ? 'Editor' : 'Viewer'}</p>
            <Link className="underline" href="/crm/companies">
                Companies
            </Link>
            <Link className="underline" href="/crm/contacts">
                Contacts
            </Link>
        </main>
    );
}
