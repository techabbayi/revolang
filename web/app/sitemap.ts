import type { MetadataRoute } from "next";

export default function sitemap(): MetadataRoute.Sitemap {
  const base = "https://github.com/techabbayi/revolang";
  const now = new Date();
  return [
    { url: `${base}/`, lastModified: now },
    { url: `${base}/guide`, lastModified: now },
    { url: `${base}/download`, lastModified: now },
    { url: `${base}/license`, lastModified: now },
    { url: `${base}/privacy`, lastModified: now },
    { url: `${base}/terms`, lastModified: now },
    { url: `${base}/security`, lastModified: now },
  ];
}
