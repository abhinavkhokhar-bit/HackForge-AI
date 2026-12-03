import { DEMO_OPPORTUNITIES } from "@/lib/demo/dataset";
import OpportunityDetailClient from "./OpportunityDetailClient";

export function generateStaticParams() {
  const params: { id: string }[] = [];
  const seen = new Set<string>();
  for (const item of DEMO_OPPORTUNITIES) {
    const { id, slug } = item.detail;
    if (!seen.has(id)) {
      seen.add(id);
      params.push({ id });
    }
    if (!seen.has(slug)) {
      seen.add(slug);
      params.push({ id: slug });
    }
  }
  return params;
}

export default function OpportunityDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return <OpportunityDetailClient params={params} />;
}
