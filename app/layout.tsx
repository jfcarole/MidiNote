import Link from 'next/link'
import './globals.css'

export const metadata = {
  title: 'Klangio : transcription musicale IA en partition',
  description: 'Transcrivez chansons, MP3 et vidéos YouTube en partitions, tablatures et MIDI grâce à l\'IA. Essai gratuit, sans compte.',
  icons: [
    {
      rel: 'icon',
      type: 'image/x-icon',
      url: '/favicon.ico',
    },
  ],
}

export default function RootLayout({
  children,
}: {
  children: React.ReactNode
}) {
  return (
    <html lang="fr" className="font-sans">
      <body className="bg-[var(--color-bg-primary)] text-[var(--color-text-primary)] antialiased selection:bg-[var(--color-fefffead)] selection:text-[var(--color-111218)]">
        <nav className="fixed top-0 left-0 right-0 z-50 bg-[var(--color-bg-primary)]/80 backdrop-blur-md border-b border-white/10">
          <div className="container h-16 flex items-center justify-between">
            <div className="flex items-center gap-8">
              <div className="text-2xl font-bold text-[var(--color-primary)]">Klangio</div>
              <nav className="hidden md:flex items-center gap-6 text-sm font-medium">
                <Link href="/" className="hover:text-[var(--color-primary)] transition-colors">Accueil</Link>
                <Link href="/fr/transcription-studio/" className="hover:text-[var(--color-primary)] transition-colors">Studio</Link>
                <Link href="/fr/transcription-plugin/" className="hover:text-[var(--color-primary)] transition-colors">Plugin</Link>
                <Link href="/fr/api/" className="hover:text-[var(--color-primary)] transition-colors">API</Link>
                <Link href="/fr/guitar2tabs/" className="hover:text-[var(--color-primary)] transition-colors">Guitar2Tabs</Link>
                <Link href="/fr/piano2notes/" className="hover:text-[var(--color-primary)] transition-colors">Piano2Notes</Link>
              </nav>
            </div>
            <div className="flex items-center gap-4">
              <Link href="/" className="text-sm font-medium hover:text-[var(--color-primary)] transition-colors">Connexion</Link>
              <Link href="/" className="bg-[var(--color-primary)] text-[var(--color-text-dark)] px-4 py-2 rounded-full text-sm font-semibold hover:bg-[var(--color-primary-dark)]">Essayez gratuitement</Link>
            </div>
          </div>
        </nav>
        <main>{children}</main>
      </body>
    </html>
  )
}