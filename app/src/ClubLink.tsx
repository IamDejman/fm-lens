import { useContext, type ReactNode } from "react";
import { Button } from "./ui";
import { EditorContext } from "./useProfileEditing";

/** Only club UIDs belong here, including when a club is reached from a stadium. */
export function ClubLink({ uid, children }: { uid: number; children: ReactNode }) {
  const { openClubOverview } = useContext(EditorContext);
  if (!openClubOverview) return <>{children}</>;
  return (
    <Button className="club-link" onClick={() => openClubOverview(uid)}>
      {children}
    </Button>
  );
}
