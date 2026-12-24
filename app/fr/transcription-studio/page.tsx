export const metadata = {
  title: 'Klangio : transcription studio | klang.io',
  description: 'Transcrivez vos chansons, MP3 et vidéos YouTube en partitions, tablatures et MIDI grâce à l\'IA.',
}

export default function TranscriptionStudioPage() {
  return (
    <main className="relative min-h-screen">
      {/* Hero section */}
      <section className="hero section-dark-bg">
        <div className="container">
          <h1 className="hero-title">Transcription musicale par IA de l&apos;audio à la partition</h1>
          <p className="hero-subtitle">Transcrivez votre musique en trois étapes</p>
        </div>
      </section>

      {/* Main content */}
      <section className="section transcription-main">
        <div className="container">
          <h2 className="section-title">Transformez toute musique en Partitions , Tablatures de guitare , MusicXML , MIDI</h2>
          <p className="text-content">Transformez vos enregistrements audio en partitions précises grâce à notre technologie d&apos;intelligence artificielle.</p>
        </div>
      </section>

      {/* Three steps */}
      <section className="section steps">
        <div className="container">
          <h2 className="section-title">Transcrivez votre musique en trois étapes</h2>
          <div className="grid-3col">
            <div>
              <h3>1</h3>
              <p>Téléchargez votre fichier audio ou vidéo</p>
            </div>
            <div>
              <h3>2</h3>
              <p>L&apos;IA transcrit votre musique</p>
            </div>
            <div>
              <h3>3</h3>
              <p>Obtenez votre partition ou tablature</p>
            </div>
          </div>
        </div>
      </section>

      {/* How it works */}
      <section className="section featurette bg-fefeff17">
        <div className="container">
          <h2 className="section-title">Écoutez, modifiez et exportez</h2>
          <p className="text-content">De l&apos;enregistrement aux notes que vous pouvez jouer</p>
        </div>
      </section>

      {/* Results */}
      <section className="section">
        <div className="container">
          <h2 className="section-title">Obtenez une partition quand il n&apos;existe aucune</h2>
          <p className="text-content">Obtenez des tablatures plutôt que des partitions</p>
        </div>
      </section>

      {/* Steps */}
      <section className="section step bg-1c1d21">
        <div className="container">
          <div className="steps">
            <div className="step">
              <div className="step-number">1</div>
              <div className="step-desc">Enregistrez votre audio</div>
            </div>
            <div className="step">
              <div className="step-number">2</div>
              <div className="step-desc">L&apos;IA analyse et transcrit</div>
            </div>
            <div className="step">
              <div className="step-number">3</div>
              <div className="step-desc">Téléchargez votre partition</div>
            </div>
          </div>
        </div>
      </section>

      {/* Apprends un morceau entendu */}
      <section className="section offers bg-fefeff17">
        <div className="container">
          <h2 className="section-title">Apprends un morceau entendu</h2>
          <div className="grid-3col offers">
            <div className="offer-card">
              <div className="offer-title">Transformez votre musique en partition modifiable en 3 étapes</div>
              <div className="offer-price">49€/mois</div>
              <span className="offer-tag">Commencer</span>
            </div>
            <div className="offer-card">
              <div className="offer-title">Choisissez ce que vous voulez transcrire</div>
              <div className="offer-price">Modification incluse</div>
              <span className="offer-tag">Personnaliser</span>
            </div>
            <div className="offer-card">
              <div className="offer-title">Écoutez, modifiez et exportez</div>
              <div className="offer-price">Support formats multiples</div>
              <span className="offer-tag">Exporter</span>
            </div>
          </div>
        </div>
      </section>

      {/* Apprend votre partie instrumentale */}
      <section className="section bg-1c1d21">
        <div className="container">
          <h2 className="section-title">Apprends votre partie instrumentale</h2>
          <div className="features">
            <div className="feature-card">
              <h3>Modifiez votre partition dans le navigateur</h3>
              <p>Apportez des modifications directement dans votre navigateur.</p>
            </div>
            <div className="feature-card">
              <h3>Transcrivez des chansons entières</h3>
              <p>Transformez des chansons complètes en partitions précises.</p>
            </div>
            <div className="feature-card">
              <h3>Notation adaptée à chaque instrument</h3>
              <p>Pour piano, guitare, chant, batterie et plus.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Transcription IA avancée */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title">Transcription IA avancée</h2>
          <div className="features">
            <div className="feature-card">
              <h3>Modifiez votre partition dans le navigateur</h3>
              <p>Apportez des modifications directement dans votre navigateur.</p>
            </div>
            <div className="feature-card">
              <h3>Transcrivez des chansons entières</h3>
              <p>Transformez des chansons complètes en partitions précises.</p>
            </div>
            <div className="feature-card">
              <h3>Notation adaptée à chaque instrument</h3>
              <p>Pour piano, guitare, chant, batterie et plus.</p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing section */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title">Des modes pour chaque enregistrement</h2>
          <div className="grid-3col offers">
            <div className="offer-card">
              <div className="offer-title">Free</div>
              <div className="offer-price">€0.00</div>
              <span className="offer-tag">Essayez gratuit</span>
            </div>
            <div className="offer-card">
              <div className="offer-title">Pro</div>
              <div className="offer-price">€5.54</div>
              <span className="offer-tag">Populaire</span>
            </div>
            <div className="offer-card">
              <div className="offer-title">Ultimate</div>
              <div className="offer-price">€8.17</div>
              <span className="offer-tag">Maximum</span>
            </div>
          </div>
        </div>
      </section>

      {/* CTA / get started */}
      <section className="section bg-fefeff17">
        <div className="container">
          <h2 className="section-title">Prêt à transformer vos enregistrements en partitions ?</h2>
          <div className="hero-cta">Commencer gratuitement</div>
        </div>
      </section>
    </main>
  )
}