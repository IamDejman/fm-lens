import { useEffect, useState } from "react";
import { call } from "./api";
import type { TopPlaces } from "./types";

export function useTopPlaces(active: boolean, version: number) {
  const [places, setPlaces] = useState<TopPlaces | null>(null);
  useEffect(() => {
    if (!active) {
      return;
    }
    let cancelled = false;
    call<TopPlaces>("top_places_list")
      .then((found) => !cancelled && setPlaces(found))
      .catch(() => !cancelled && setPlaces({ continents: [], nations: [], divisions: [] }));
    return () => {
      cancelled = true;
    };
  }, [active, version]);

  return places;
}
