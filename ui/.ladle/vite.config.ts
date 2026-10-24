import tailwindcss from '@tailwindcss/vite'
import path from 'node:path'

// Ladle brings its own Vite and React plugin; the app's config targets a newer Vite.
export default {
  plugins: [tailwindcss()],
  resolve: { alias: { '@': path.resolve(__dirname, '../src') } },
}
