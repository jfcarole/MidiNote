import Link from 'next/link'

export const metadata = {
  title: 'Klangio : transcription musicale IA en partition | klang.io',
  description:
    'Transcrivez vos enregistrements audio en partitions, tablatures et fichiers MIDI grâce à l’IA. Essai gratuit, sans compte.',
}

const steps = [
  {
    n: '1',
    title: 'Ajoutez votre musique',
    text: 'Importez un fichier audio ou vidéo, collez un lien YouTube, Instagram ou TikTok, ou enregistrez-vous en direct.',
  },
  {
    n: '2',
    title: 'Choisissez vos instruments',
    text: 'Indiquez ce que vous voulez transcrire : piano, guitare, chant, batterie, cordes et plus encore.',
  },
  {
    n: '3',
    title: 'Écoutez, modifiez et exportez',
    text: 'Suivez les notes pendant la lecture, corrigez les détails dans l’éditeur et exportez en PDF, MIDI ou MusicXML.',
  },
]

const features = [
  {
    icon: '♪',
    title: 'Précision IA',
    text: 'Des transcriptions fiables pour piano, guitare, chant, batterie et bien plus.',
  },
  {
    icon: '⇄',
    title: 'Plusieurs formats',
    text: 'Exportez en PDF, MIDI, MusicXML, Guitar Pro ou LilyPond selon l’application.',
  },
  {
    icon: '◇',
    title: 'Interface intuitive',
    text: 'Un éditeur simple pour suivre, corriger et transposer votre partition.',
  },
]

const offers = [
  { name: 'Free', price: '0 €', tag: 'Essai gratuit', featured: false },
  { name: 'Pro', price: '4,08 €', tag: 'Populaire', featured: true },
  { name: 'Ultimate', price: '8,17 €', tag: 'Maximum', featured: false },
]

export default function HomePage() {
  return (
    <main className="relative min-h-screen bg-deep">
      {/* ===== HERO ===== */}
      <section className="hero hero-accent pt-32 pb-24 text-center">
        <div className="container max-w-container">
          <span className="inline-block rounded-full border border-white/10 bg-white/5 px-4 py-1.5 text-xs font-semibold uppercase tracking-wide text-[var(--color-primary)]">
            Soldes d’hiver : 30 % de réduction
          </span>
          <h1 className="hero-title mx-auto mt-6 max-w-4xl text-4xl font-bold leading-tight text-white md:text-6xl">
            Transcription musicale par IA de l’audio à la partition
          </h1>
          <p className="mx-auto mt-6 max-w-2xl text-lg text-[var(--color-text-body)]">
            Importez un MP3, collez un lien YouTube ou enregistrez-vous, puis obtenez des
            partitions, tablatures et fichiers MIDI à jouer, modifier et exporter. Essai
            gratuit, sans compte.
          </p>

          <div className="input-row mt-10">
            <input
              className="input"
              type="text"
              placeholder="Collez un lien YouTube, Instagram ou TikTok…"
              aria-label="Lien YouTube, Instagram ou TikTok"
            />
            <Link href="/fr/transcription-studio/" className="btn btn-primary btn-lg shrink-0">
              Commencer gratuitement
            </Link>
          </div>

          <dl className="mx-auto mt-16 grid max-w-3xl grid-cols-3 gap-6 text-center">
            <div>
              <dt className="text-xs uppercase tracking-wide text-[var(--color-text-dim)]">Transcriptions</dt>
              <dd className="mt-1 text-2xl font-bold text-white">15 M+</dd>
            </div>
            <div>
              <dt className="text-xs uppercase tracking-wide text-[var(--color-text-dim)]">Utilisateurs</dt>
              <dd className="mt-1 text-2xl font-bold text-white">1,7 M+</dd>
            </div>
            <div>
              <dt className="text-xs uppercase tracking-wide text-[var(--color-text-dim)]">Depuis</dt>
              <dd className="mt-1 text-2xl font-bold text-white">2018</dd>
            </div>
          </dl>
        </div>
      </section>

      {/* ===== HOW IT WORKS ===== */}
      <section className="section bg-1c1d21 py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              Comment ça marche
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              Transcrivez votre musique en trois étapes.
            </p>
          </div>

          <div className="grid gap-6 md:grid-cols-3">
            {steps.map((s) => (
              <div key={s.n} className="card-panel text-center">
                <span className="step-number">{s.n}</span>
                <h3 className="text-lg font-semibold text-white">{s.title}</h3>
                <p className="mt-2 text-sm text-[var(--color-text-body)]">{s.text}</p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* ===== FEATURES ===== */}
      <section className="section bg-deep py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              Pourquoi choisir Klangio
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              Transformez vos enregistrements audio en partitions précises grâce à notre
              technologie d’intelligence artificielle.
            </p>
          </div>

          <div className="card-3 md:grid-cols-3">
            {features.map((f) => (
              <article key={f.title} className="card-panel">
                <div className="feature-icon">{f.icon}</div>
                <h3 className="text-lg font-semibold text-white">{f.title}</h3>
                <p className="mt-2 text-sm text-[var(--color-text-body)]">{f.text}</p>
              </article>
            ))}
          </div>
        </div>
      </section>

      {/* ===== FOR MUSICISTS ===== */}
      <section className="section bg-1c1d21 py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              Pour les musiciens
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              De l’enregistrement aux notes que vous pouvez jouer.
            </p>
          </div>

          <div className="card-3 md:grid-cols-2">
            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Apprenez un morceau entendu</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Collez un lien YouTube ou importez le morceau et obtenez la partition pour
                jouer avec dans Transcription Studio.
              </p>
              <Link
                href="/fr/transcription-studio/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Ouvrir Transcription Studio
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">
                Obtenez une partition quand il n’en existe aucune
              </h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Pas de partition disponible ? Transcrivez vous-même l’enregistrement et
                téléchargez le résultat au format PDF.
              </p>
              <Link
                href="/fr/transcription-studio/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Découvrir
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">
                Apprenez votre partie instrumentale
              </h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Isolez votre partie dans le d’enregistrement d’un groupe. Les pianistes
                peuvent aussi utiliser Piano2Notes, et les batteurs Drum2Notes.
              </p>
              <Link
                href="/fr/piano2notes/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Piano2Notes
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">
                Obtenez des tablatures plutôt que des partitions
              </h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Transformez vos enregistrements de guitare, basse ou ukulélé en
                tablatures avec Guitar2Tabs.
              </p>
              <Link
                href="/fr/piano2notes/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Découvrir
              </Link>
            </article>
          </div>
        </div>
      </section>

      {/* ===== FOR COMPOSERS ===== */}
      <section className="section bg-deep py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              Pour les compositeurs et producteurs
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              De l’audio aux partitions et fichiers MIDI.
            </p>
          </div>

          <div className="card-3 md:grid-cols-3">
            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Transformez vos idées en partitions</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Enregistrez une mélodie ou une démo et obtenez une partition modifiable à
                peaufiner et à partager.
              </p>
              <Link
                href="/fr/transcription-studio/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Ouvrir Transcription Studio
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">
                De l’audio au MIDI dans votre DAW
              </h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Transcrivez vos enregistrements en MIDI avec le Transcription Plugin dans
                Logic Pro, Ableton Live ou FL Studio.
              </p>
              <Link
                href="/fr/transcription-plugin/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Découvrir le plugin
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Arrangez plus vite</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Créez à partir d’un enregistrement un arrangement jouable pour piano,
                guitare ou une lead sheet, puis peaufinez-le.
              </p>
              <Link
                href="/fr/transcription-studio/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Créer un arrangement
              </Link>
            </article>
          </div>
        </div>
      </section>

      {/* ===== FOR ORGANIZATIONS ===== */}
      <section className="section bg-1c1d21 py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              La transcription musicale à grande échelle
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              Le moteur de chaque application Klangio, disponible pour votre catalogue,
              votre produit ou votre école de musique.
            </p>
          </div>

          <div className="card-3 md:grid-cols-3">
            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Transcrivez des catalogues entiers</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Envoyez-nous de grandes collections et récupérez les partitions,
                tablatures, fichiers MIDI ou MusicXML de chaque morceau.
              </p>
              <Link
                href="/fr/api/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Transcrire votre catalogue
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Créez avec l’API Klangio</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Ajoutez la transcription musicale, la reconnaissance d’accords et l’export
                MIDI à votre application ou plateforme.
              </p>
              <Link
                href="/fr/api/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Découvrir l’API
              </Link>
            </article>

            <article className="card-panel">
              <h3 className="text-lg font-semibold text-white">Enseignez avec de vrais enregistrements</h3>
              <p className="mt-2 text-sm text-[var(--color-text-body)]">
                Intégrez Klangio à votre école de musique et transformez des chansons et
                des enregistrements d’élèves en supports de cours.
              </p>
              <Link
                href="/fr/api/"
                className="btn btn-ghost btn-sm mt-4"
              >
                Klangio pour les écoles
              </Link>
            </article>
          </div>
        </div>
      </section>

      {/* ===== PRICING ===== */}
      <section id="pricing" className="section bg-deep py-20">
        <div className="container max-w-container">
          <div className="section-title-wrap">
            <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
              Tarifs simples
            </h2>
            <p className="mt-4 text-[var(--color-text-body)]">
              Essai gratuit, sans carte bancaire. La version gratuite transcrit les 30
              premières secondes.
            </p>
          </div>

          <div className="grid gap-6 md:grid-cols-3">
            {offers.map((o) => (
              <div
                key={o.name}
                className={o.featured ? 'offer-card featured text-center' : 'offer-card text-center'}
              >
                <div className="offer-title text-sm uppercase tracking-wide text-[var(--color-text-dim)]">
                  {o.name}
                </div>
                <div className="offer-price text-white">{o.price}</div>
                <span className="offer-tag">{o.tag}</span>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* ===== CTA ===== */}
      <section id="cta" className="section hero-accent py-20 text-center">
        <div className="container max-w-container">
          <h2 className="section-title text-3xl font-bold text-white md:text-5xl">
            Testez la transcription musicale par IA avec votre propre morceau
          </h2>
          <p className="mx-auto mt-4 max-w-2xl text-[var(--color-text-body)]">
            Importez un fichier ou collez un lien YouTube et obtenez gratuitement les 30
            premières secondes en partition. Aucun compte requis.
          </p>
          <div className="input-row mt-10">
            <input
              className="input"
              type="text"
              placeholder="Collez un lien YouTube…"
              aria-label="Lien YouTube"
            />
            <Link href="/fr/transcription-studio/" className="btn btn-primary btn-lg shrink-0">
              Commencer gratuitement
            </Link>
          </div>
        </div>
      </section>

      {/* ===== FOOTER ===== */}
      <footer className="border-t border-white/10 bg-deep">
        <div className="container max-w-container">
          <div className="footer-wrapper">
            <p className="footer-text">© 2026 Klangio. Tous droits réservés.</p>
            <nav className="footer-links" aria-label="Navigation pied de page">
              <Link href="/fr/transcription-studio/" className="footer-link">Studio</Link>
              <Link href="/fr/transcription-plugin/" className="footer-link">Plugin</Link>
              <Link href="/fr/api/" className="footer-link">API</Link>
              <Link href="/fr/piano2notes/" className="footer-link">Piano2Notes</Link>
              <Link href="/" className="footer-link">Accueil</Link>
            </nav>
          </div>
        </div>
      </footer>
    </main>
  )
}