import { Form } from '@inertiajs/react';
import { CrmScreen, FormErrors, button, field } from '../../components/CrmScreen';

interface Task {
    id: number;
    title: string;
    due_on: string;
    completed_at: string | null;
}

export default function Tasks({ tasks, can_edit }: { tasks: Task[]; can_edit: boolean }) {
    return (
        <CrmScreen title="Tasks">
            {can_edit && (
                <Form action="/crm/tasks" method="post" resetOnSuccess className="grid gap-3">
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1">
                                Task
                                <input className={field} name="title" required />
                            </label>
                            <label className="grid gap-1">
                                Due date
                                <input className={field} name="due_on" type="date" required />
                            </label>
                            <FormErrors errors={errors} />
                            <button className={button} disabled={processing}>
                                Add task
                            </button>
                        </>
                    )}
                </Form>
            )}
            {tasks.length === 0 && <p>No tasks yet.</p>}
            {tasks.map((task) => (
                <article key={task.id} className="grid gap-2 rounded border p-4">
                    <h2 className="font-semibold">{task.title}</h2>
                    <p>
                        Due <time dateTime={task.due_on}>{task.due_on}</time>
                    </p>
                    {task.completed_at ? (
                        <p>Complete</p>
                    ) : (
                        can_edit && (
                            <Form action={'/crm/tasks/' + task.id + '/completion'} method="post">
                                <button className={button}>Mark complete</button>
                            </Form>
                        )
                    )}
                </article>
            ))}
        </CrmScreen>
    );
}
