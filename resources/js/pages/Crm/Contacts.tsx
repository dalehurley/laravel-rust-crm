import { Form } from '@inertiajs/react';
import { CrmScreen, FormErrors, button, field } from '../../components/CrmScreen';

interface Contact {
    id: number;
    name: string;
    email: string;
    company_id: number | null;
}

interface Company {
    id: number;
    name: string;
}

function ContactForm({ contact, companies }: { contact?: Contact; companies: Company[] }) {
    return (
        <Form
            action={contact ? '/crm/contacts/' + contact.id : '/crm/contacts'}
            method={contact ? 'patch' : 'post'}
            transform={(data) => ({ ...data, company_id: data.company_id ? Number(data.company_id) : null })}
            resetOnSuccess={contact ? false : true}
            className="grid gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <label className="grid gap-1">
                        Name
                        <input className={field} name="name" defaultValue={contact?.name} required />
                    </label>
                    <label className="grid gap-1">
                        Email
                        <input className={field} name="email" type="email" defaultValue={contact?.email} required />
                    </label>
                    <label className="grid gap-1">
                        Company
                        <select className={field} name="company_id" defaultValue={contact?.company_id ?? ''}>
                            <option value="">No company</option>
                            {companies.map((company) => (
                                <option key={company.id} value={company.id}>
                                    {company.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <FormErrors errors={errors} />
                    <button className={button} disabled={processing}>
                        {contact ? 'Save changes' : 'Add contact'}
                    </button>
                </>
            )}
        </Form>
    );
}

export default function Contacts({
    contacts,
    companies,
    export_generated_at,
    can_edit,
}: {
    contacts: Contact[];
    companies: Company[];
    export_generated_at: string | null;
    can_edit: boolean;
}) {
    return (
        <CrmScreen title="Contacts">
            <a className="w-fit underline" href="/crm/contacts.json">
                Contact feed (JSON)
            </a>
            <section className="grid gap-2">
                {can_edit && (
                    <Form action="/crm/contact-export" method="post">
                        <button className={button}>Queue contact export</button>
                    </Form>
                )}
                {export_generated_at ? (
                    <a className="w-fit underline" href="/crm/contact-export">
                        Download contact export ({export_generated_at})
                    </a>
                ) : (
                    <p>No export generated yet. Refresh after the worker runs.</p>
                )}
            </section>
            {can_edit && <ContactForm companies={companies} />}
            {contacts.length === 0 && <p>No contacts yet.</p>}
            {contacts.map((contact) => (
                <article key={contact.id} className="grid gap-3 rounded border p-4">
                    <h2 className="font-semibold">{contact.name}</h2>
                    <p>{contact.email}</p>
                    <p>{companies.find((company) => company.id === contact.company_id)?.name ?? 'No company'}</p>
                    {can_edit && (
                        <>
                            <ContactForm contact={contact} companies={companies} />
                            <Form action={'/crm/contacts/' + contact.id} method="delete">
                                <button className="text-red-700 underline">Delete {contact.name}</button>
                            </Form>
                        </>
                    )}
                </article>
            ))}
        </CrmScreen>
    );
}
