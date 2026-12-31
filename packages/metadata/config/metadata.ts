import type { Metadata } from "next"

import { baseKeywords } from "./keywords"
export { baseKeywords } from "./keywords"

const defaultDescription =
  "Digital loyalty programs for businesses and their customers. Collec helps local businesses reward their regulars, run stamp-card style programs without paper, and turn occasional visitors into returning customers."

export interface MetadataConfig extends Omit<Metadata, "description" | "keywords"> {
  name: string
  /** Canonical site URL. Omit until the deployment domain is known so no placeholder URLs are emitted. */
  url?: string
  ogImage?: string
  description?: string
  keywords?: string[]
}

export function createMetadata(config: MetadataConfig): Metadata {
  const {
    name,
    url,
    ogImage = url ? `${url}/og.png` : "/og.png",
    description = defaultDescription,
    keywords = baseKeywords,
    ...rest
  } = config

  return {
    title: {
      default: name,
      template: `%s · ${name}`,
    },
    description,
    keywords,
    authors: [
      {
        name: "Collec",
        ...(url ? { url } : {}),
      },
    ],
    creator: "Collec",
    openGraph: {
      type: "website",
      locale: "en_US",
      ...(url ? { url } : {}),
      title: name,
      description,
      siteName: name,
      ...(config.openGraph || {}),
    },
    twitter: {
      card: "summary_large_image",
      title: name,
      description,
      images: [ogImage],
      ...(config.twitter || {}),
    },
    icons: {
      icon: "/favicon.ico",
    },
    manifest: "/site.webmanifest",
    ...rest,
  }
}
