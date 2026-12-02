import { Form } from '@inertiajs/react';
import { CrmScreen, FormErrors, button, field } from '../../components/CrmScreen';

export default function Companies({
    companies,
    can_edit,
}: {
    companies: { id: number; name: string }[];
    can_edit: boolean;
}) {
    return (
        <CrmScreen title="Companies">
            {can_edit && (
                <Form action="/crm/companies" method="post" resetOnSuccess className="grid gap-3">
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1">
                                Company name
                                <input className={field} name="name" required />
                            </label>
                            <FormErrors errors={errors} />
                            <button className={button} disabled={processing}>
                                Add company
                            </button>
                        </>
                    )}
                </Form>
            )}
            {companies.length ? (
                <ul className="grid gap-2">
                    {companies.map((company) => (
                        <li key={company.id}>{company.name}</li>
                    ))}
                </ul>
            ) : (
                <p>No companies yet.</p>
            )}
        </CrmScreen>
    );
}
