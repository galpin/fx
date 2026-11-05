import { Badge } from '@/components/ui/badge'

const tones: Record<string, string> = {
  bug: 'label-red',
  enhancement: 'label-blue',
  feature: 'label-blue',
  chore: 'label-overlay',
  'good first issue': 'label-green',
  'fx: needs info': 'label-yellow',
  p1: 'label-mauve',
  yolo: 'label-red',
}

export function Label({ name }: { name: string }) {
  const tone = tones[name]
  return (
    <Badge variant="outline" className={`h-auto rounded-full px-2 py-0.5 font-normal ${tone ?? 'border-input text-muted-foreground'}`}>
      {name}
    </Badge>
  )
}
