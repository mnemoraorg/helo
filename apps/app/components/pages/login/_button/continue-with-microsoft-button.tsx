import type { JSX } from "react"

import { Microsoft } from "@thesvg/react"

import { Button } from "@repo/ui-w/shared/button/button"

export function ContinueWithMicrosoftButton(): JSX.Element {
  return (
    <Button className="w-full" disabled size="lg" type="button" variant="outline">
      <Microsoft />
      Continue with Microsoft
    </Button>
  )
}
