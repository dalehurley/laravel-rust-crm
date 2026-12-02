import { Form } from '@inertiajs/react';
import { CrmScreen, FormErrors, button, field } from '../../components/CrmScreen';

interface Contact {
    id: number;
    name: string;
    email: string;
}

function ContactForm({ contact }: { contact?: Contact }) {
    return (
        <Form
            action={contact ? '/crm/contacts/' + contact.id : '/crm/contacts'}
            method={contact ? 'patch' : 'post'}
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
                    <FormErrors errors={errors} />
                    <button className={button} disabled={processing}>
                        {contact ? 'Save changes' : 'Add contact'}
                    </button>
                </>
            )}
        </Form>
    );
}

export default function Contacts({ contacts, can_edit }: { contacts: Contact[]; can_edit: boolean }) {
    return (
        <CrmScreen title="Contacts">
            {can_edit && <ContactForm />}
            {contacts.length === 0 && <p>No contacts yet.</p>}
            {contacts.map((contact) => (
                <article key={contact.id} className="grid gap-3 rounded border p-4">
                    <h2 className="font-semibold">{contact.name}</h2>
                    <p>{contact.email}</p>
                    {can_edit && (
                        <>
                            <ContactForm contact={contact} />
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
