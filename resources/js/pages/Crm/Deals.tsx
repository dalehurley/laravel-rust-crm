import { Form } from '@inertiajs/react';
import { CrmScreen, FormErrors, button, field } from '../../components/CrmScreen';

const stages = ['prospect', 'qualified', 'won', 'lost'] as const;
type Stage = (typeof stages)[number];

interface Deal {
    id: number;
    name: string;
    amount_cents: number;
    stage: Stage;
}

export default function Deals({ deals, can_edit }: { deals: Deal[]; can_edit: boolean }) {
    return (
        <CrmScreen title="Deals">
            {can_edit && (
                <Form action="/crm/deals" method="post" resetOnSuccess className="grid gap-3">
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1">
                                Deal name
                                <input className={field} name="name" required />
                            </label>
                            <label className="grid gap-1">
                                Amount in AUD cents
                                <input className={field} name="amount_cents" type="number" min="0" required />
                            </label>
                            <FormErrors errors={errors} />
                            <button className={button} disabled={processing}>
                                Add deal
                            </button>
                        </>
                    )}
                </Form>
            )}
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {stages.map((stage) => (
                    <section key={stage} className="grid content-start gap-3 rounded bg-slate-100 p-3">
                        <h2 className="font-bold capitalize">{stage}</h2>
                        {deals
                            .filter((deal) => deal.stage === stage)
                            .map((deal) => (
                                <article key={deal.id} className="grid gap-2 rounded bg-white p-3">
                                    <h3 className="font-semibold">{deal.name}</h3>
                                    <p>
                                        {new Intl.NumberFormat('en-AU', { style: 'currency', currency: 'AUD' }).format(
                                            deal.amount_cents / 100,
                                        )}
                                    </p>
                                    {can_edit && (
                                        <Form action={'/crm/deals/' + deal.id} method="patch" className="grid gap-2">
                                            {({ errors, processing }) => (
                                                <>
                                                    <label className="grid gap-1">
                                                        Stage
                                                        <select
                                                            name="stage"
                                                            defaultValue={deal.stage}
                                                            className={field}
                                                        >
                                                            {stages.map((value) => (
                                                                <option key={value}>{value}</option>
                                                            ))}
                                                        </select>
                                                    </label>
                                                    <FormErrors errors={errors} />
                                                    <button className={button} disabled={processing}>
                                                        Move
                                                    </button>
                                                </>
                                            )}
                                        </Form>
                                    )}
                                </article>
                            ))}
                    </section>
                ))}
            </div>
        </CrmScreen>
    );
}
