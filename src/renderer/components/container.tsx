interface IContainerPage {
    title: string;
    children: React.ReactNode;
}

export default function Container({ title, children }: IContainerPage) {
    return (
        <div className='container-page'>
            <header className="text-light">
                {title}
            </header>

            {children}
        </div>
    )
}