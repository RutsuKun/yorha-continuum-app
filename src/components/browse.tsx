import { ModManifest } from "../interfaces";
import BrowseCard from "./browse-card";

interface IBrowsePage {
    manifests: ModManifest[];
}

export default function Browse({ manifests }: IBrowsePage) {
    return (
        <section className='browse-page'>
            {
                manifests.map((manifest) => (
                    <BrowseCard manifest={manifest} key={`manifest-${manifest.id}`} />
                ))
            }
        </section>
    )
}