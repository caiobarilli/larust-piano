interface Props {
    laravelVersion: string;
}

export default function Welcome({ laravelVersion }: Props) {
    return (
        <main className="flex min-h-screen flex-col items-center justify-center bg-zinc-950 px-6 text-zinc-100">
            <div className="w-full max-w-xl rounded-2xl border border-zinc-800 bg-zinc-900/70 p-8 shadow-xl">
                <p className="text-xs font-semibold uppercase tracking-[0.2em] text-amber-400">Fundação Técnica</p>
                <h1 className="mt-3 text-3xl font-semibold tracking-tight text-white">la Rust Piano</h1>
                <p className="mt-3 text-sm leading-6 text-zinc-300">
                    Plataforma web em Laravel for Rust preparada para a futura camada de catálogo, perfis e
                    acompanhamento de prática musical.
                </p>

                <dl className="mt-6 grid grid-cols-2 gap-4 border-t border-zinc-800 pt-6 text-xs">
                    <div>
                        <dt className="text-zinc-400">Framework</dt>
                        <dd className="mt-1 font-medium text-zinc-100">Laravel for Rust v{laravelVersion}</dd>
                    </div>
                    <div>
                        <dt className="text-zinc-400">Healthcheck</dt>
                        <dd className="mt-1 font-medium text-emerald-400">/up · /api/version</dd>
                    </div>
                </dl>
            </div>
        </main>
    );
}
