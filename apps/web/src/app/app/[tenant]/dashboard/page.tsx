export default async function DashboardPage({ params }: { params: Promise<{ tenant: string }> }) {
  const { tenant } = await params;
  // El tenant de la URL es solo un candidato: la API lo valida contra la sesión (docs/04).
  return (
    <>
      <h1>Panel</h1>
      <p className="muted">Negocio solicitado: {tenant}. Contenido real a partir de P02.</p>
    </>
  );
}
