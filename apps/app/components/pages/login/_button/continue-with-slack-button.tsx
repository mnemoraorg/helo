import type { JSX } from "react"

import { Slack } from "@thesvg/react"

import { Button } from "@repo/ui-w/shared/button/button"

export function ContinueWithSlackButton(): JSX.Element {
  return (
    <Button className="w-full" disabled size="lg" type="button" variant="outline">
      <Slack />
      Continue with Slack
    </Button>
  )
}
