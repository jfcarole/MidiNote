export const metadata = {
  title: 'Klangio : transcription plugin | klang.io',
  description: 'Intégrez la transcription musicale IA dans votre plugin DAW ou application.',
}

export default function TranscriptionPluginPage() {
  return (
    <main className="relative min-h-screen">
      {/* Hero section */}
      <section className="hero section-dark-bg">
        <div className="container">
          <h1 className="hero-title text-48px">Transcription musicale par IA de l&apos;audio à la partition</h1>
          <p className="hero-subtitle text-18px text-text">Transcrivez votre musique en trois étapes</p>
        </div>
      </section>

      {/* Apprends un morceau entendu */}
      <section className="section featurette bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Apprends un morceau entendu</h2>
          <p className="text-content text-14-4px text-muted">Transformez vos enregistrements audio en partitions précises grâce à notre technologie d&apos;intelligence artificielle.</p>
        </div>
      </section>

      {/* Three steps */}
      <section className="section steps">
        <div className="container">
          <h2 className="section-title text-48px">Transcrivez votre musique en trois étapes</h2>
          <div className="grid-3col">
            <div>
              <h3 className="text-36px">1</h3>
              <p className="text-18px text-text">Téléchargez votre fichier audio ou vidéo</p>
            </div>
            <div>
              <h3 className="text-36px">2</h3>
              <p className="text-18px text-text">L&apos;IA transcrit votre musique</p>
            </div>
            <div>
              <h3 className="text-36px">3</h3>
              <p className="text-18px text-text">Obtenez votre partition ou tablature</p>
            </div>
          </div>
        </div>
      </section>

      {/* How it works */}
      <section className="section featurette bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Écoutez, modifiez et exportez</h2>
          <p className="text-content text-14-4px text-muted">De l&apos;enregistrement aux notes que vous pouvez jouer</p>
        </div>
      </section>

      {/* Results */}
      <section className="section">
        <div className="container">
          <h2 className="section-title text-48px">Obtenez une partition quand il n&apos;existe aucune</h2>
          <p className="text-content text-14-4px text-muted">Obtenez des tablatures plutôt que des partitions</p>
        </div>
      </section>

      {/* Plugin audio vers MIDI pour votre DAW */}
      <section className="section step bg-1c1d21">
        <div className="container">
          <div className="steps">
            <div className="step">
              <div className="step-number text-14px text-text">1</div>
              <div className="step-desc text-14px text-text">Enregistrez ou importez un audio</div>
            </div>
            <div className="step">
              <div className="step-number text-14px text-text">2</div>
              <div className="step-desc text-14px text-text">Transcrivez dans le cloud</div>
            </div>
            <div className="step">
              <div className="step-number text-14px text-text">3</div>
              <div className="step-desc text-14px text-text">Glissez le MIDI dans votre DAW</div>
            </div>
          </div>
        </div>
      </section>

      {/* Apprend votre partie instrumentale */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Apprend votre partie instrumentale</h2>
          <div className="features">
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Mix complets, pistes séparées</h3>
              <p className="text-content text-14px text-muted">Gérez chaque élément de votre mixage séparément.</p>
            </div>
            <div className="feature-card">
              <h3 className="text-15-2px text-text">MIDI non quantifié</h3>
              <p className="text-content text-14px text-muted">Conservez le timing naturel de votre performance.</p>
            </div>
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Chant, guitare, batterie et plus</h3>
              <p className="text-content text-14px text-muted">Prise en charge de nombreux instruments.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Transcription IA avancée */}
      <section className="section bg-1c1d21">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Transcription IA avancée</h2>
          <div className="features">
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Ajoutez un audio ou une vidéo</h3>
              <p className="text-content text-14px text-muted">Soutenez plusieurs formats d&apos;entrée.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Features */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Transformez vos prises en pistes MIDI modifiables</h2>
          <div className="features">
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Mix complets, pistes séparées</h3>
              <p className="text-content text-14px text-muted">Gérez chaque élément de votre mixage séparément.</p>
            </div>
            <div className="feature-card">
              <h3 className="text-15-2px text-text">MIDI non quantifié</h3>
              <p className="text-content text-14px text-muted">Conservez le timing naturel de votre performance.</p>
            </div>
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Chant, guitare, batterie et plus</h3>
              <p className="text-content text-14px text-muted">Prise en charge de nombreux instruments.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Plugin formats */}
      <section className="section bg-1c1d21">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">VST3, AU ou autonome</h2>
          <div className="features">
            <div className="feature-card">
              <h3 className="text-15-2px text-text">Ajoutez un audio ou une vidéo</h3>
              <p className="text-content text-14px text-muted">Soutenez plusieurs formats d&apos;entrée.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing/Customise section */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">SOLDES D&apos;HIVER - OFFRE LIMITÉE</h2>
          <div className="grid-2col offers">
            <div className="offer-card">
              <div className="offer-title text-15-2px text-text">Free</div>
              <div className="offer-price text-14px text-text">€0.00</div>
              <span className="offer-tag text-12px text-muted">Essayez gratuit</span>
            </div>
            <div className="offer-card">
              <div className="offer-title text-15-2px text-text">Pro</div>
              <div className="offer-price text-14px text-text">€5.54</div>
              <span className="offer-tag text-12px text-muted">Populaire</span>
            </div>
            <div className="offer-card">
              <div className="offer-title text-15-2px text-text">Ultimate</div>
              <div className="offer-price text-14px text-text">€8.17</div>
              <span className="offer-tag text-12px text-muted">Maximum</span>
            </div>
          </div>
          <div className="offer-card">
            <div className="offer-title text-15-2px text-text">Ultimate</div>
            <div className="offer-price text-14px text-text">€8.17</div>
            <span className="offer-tag text-12px text-muted">Maximum</span>
          </div>
        </div>
      </section>

      {/* CTA */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title text-48px heading-serif text-text">Transformez votre prochaine prise en MIDI</h2>
          <div className="hero-cta text-14px text-text">Commencer gratuitement</div>
        </div>
      </section>
    </main>
  )
}