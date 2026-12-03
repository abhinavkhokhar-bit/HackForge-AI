import { getAllStaticDemoPlanIds } from "@/lib/demo/storage";
import ExecutionWorkspaceClient from "./ExecutionWorkspaceClient";

export function generateStaticParams() {
  return getAllStaticDemoPlanIds().map((id) => ({ id }));
}

export default function ExecutionWorkspacePage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return <ExecutionWorkspaceClient params={params} />;
}
