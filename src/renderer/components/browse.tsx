import { FocusContext, useFocusable } from "@noriginmedia/norigin-spatial-navigation";
import { PlayableModManifest } from "../interfaces";
import BrowseCard from "./browse-card";

interface IBrowsePage {
    manifests: PlayableModManifest[];
    isEasterEggActive: boolean;
}

export default function Browse({ manifests, isEasterEggActive }: IBrowsePage) {
    const { ref, focusKey } = useFocusable({
        focusKey: "mod-browse"
    });

    return (
        <FocusContext.Provider value={focusKey}>
            <section className='browse-page' ref={ref}>
                {
                    manifests.filter((m) => !m.hidden || isEasterEggActive).map((manifest) => (
                        <BrowseCard manifest={manifest} key={`manifest-${manifest.id}`} />
                    ))
                }
            </section>
        </FocusContext.Provider>
    )
}
