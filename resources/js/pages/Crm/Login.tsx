import { Form, Head } from '@inertiajs/react';

export default function Login() {
    return (
        <main className="mx-auto grid min-h-screen max-w-md content-center gap-6 p-6 text-slate-900">
            <Head title="Sign in | Harbour CRM" />
            <h1 className="text-3xl font-bold">Sign in to Harbour CRM</h1>
            <Form action="/login" method="post" className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <label className="grid gap-1">
                            Email
                            <input
                                name="email"
                                type="email"
                                required
                                autoComplete="username"
                                className="rounded border p-2"
                            />
                        </label>
                        <label className="grid gap-1">
                            Password
                            <input
                                name="password"
                                type="password"
                                required
                                autoComplete="current-password"
                                className="rounded border p-2"
                            />
                        </label>
                        {Object.values(errors).map((message) => (
                            <p key={message} role="alert" className="text-red-700">
                                {message}
                            </p>
                        ))}
                        <button disabled={processing} className="rounded bg-slate-900 p-2 text-white">
                            Sign in
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
