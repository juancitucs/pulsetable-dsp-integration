% GNU Octave. Ejecutar con octave-cli -q tools/binomial.m desde el repositorio.
% La salida estándar es JSON. La traza de las ejecuciones se envía a stderr.
raiz = fileparts(fileparts(mfilename("fullpath")));
archivo = fullfile(raiz, "pulsetable-realtime", "results", "validacion", "mediciones.zip");
carpeta = tempname();
mkdir(carpeta);
unwind_protect
  archivos = unzip(archivo, carpeta);
  assert(numel(archivos) == 72);
  n = x = bloques = avisos = 0;
  % Instancias, frames, repetición, bloques, utilización máxima (%), errores CPAL, favorable.
  detalle = [];
  for i = [1 8 32]
    for f = [128 256 512 1024]
      for rep = 1:3
        base = sprintf("measurements_48000Hz_%df_%dinst_rep%d", f, i, rep);
        ruta = fullfile(carpeta, base);
        fid = fopen([ruta ".metadata.csv"], "r");
        assert(fid >= 0);
        encabezado = strsplit(strtrim(fgetl(fid)), ",");
        valores = strsplit(strtrim(fgetl(fid)), ",");
        fclose(fid);
        campo = @(nombre) str2double(valores{strcmp(encabezado, nombre)});
        assert(campo("telemetry_dropped") == 0 && campo("actual_sample_rate") == 48000);
        assert(campo("requested_frames") == f && campo("channels") == 2);
        errores = campo("cpal_errors");
        assert(isfinite(errores) && errores >= 0 && errores == fix(errores));
        datos = dlmread([ruta ".csv"], ",", 1, 0, "emptyvalue", NaN);
        % Columnas: dsp_us, work_us, frames, channels, sample_rate.
        assert(columns(datos) == 5 && all(isfinite(datos(:))) && all(datos(:,2) >= 0));
        assert(all(datos(:,3) == f & datos(:,4) == 2 & datos(:,5) == 48000));
        assert(abs(rows(datos) * f / 48000 - 30) <= 0.15);
        pico = max(100 .* datos(:,2) .* datos(:,5) ./ (1e6 .* datos(:,3)));
        favorable = (pico <= 80 && errores == 0);
        fprintf(2, "%s  bloques=%d  Umax=%.7f%%  CPAL=%d  favorable=%d\n", ...
                base, rows(datos), pico, errores, favorable);
        detalle(end+1,:) = [i, f, rep, rows(datos), pico, errores, favorable];
        n += 1;
        x += favorable;
        bloques += rows(datos);
        avisos += errores;
      endfor
    endfor
  endfor
  % Referencia condicional. Se desconoce si las ejecuciones son iid.
  p0 = 0.5;
  alfa = 0.05;
  cola = 0;
  for k = x:n
    cola += nchoosek(n,k) * p0^k * (1-p0)^(n-k);
  endfor
  % Límite inferior exacto de Clopper-Pearson, unilateral.
  inferior = 0;
  if x > 0
    inferior = betaincinv(alfa, x, n-x+1);
    assert(abs(cola - betainc(p0, x, n-x+1)) < 1e-14);
  endif
  % Para cada recuento r, P(X >= r) en el límite de la hipótesis nula.
  colas = betainc(p0, 1:n, n:-1:1);
  critico = find(colas <= alfa, 1);
  assert(critico > 1 && colas(critico-1) > alfa);
  assert(abs(colas(x) - cola) < 1e-14);
  disp(jsonencode(struct("octave", version(), "bloques", bloques, "n", n, ...
    "x", x, "avisos", avisos, "p0", p0, "alfa", alfa, "valor_p", cola, ...
    "inferior", inferior, "superior", 1, "detalle", detalle, ...
    "critico", critico, "cola_critica", colas(critico), ...
    "cola_previa", colas(critico-1))));
unwind_protect_cleanup
  if isfolder(carpeta)
    for file = glob(fullfile(carpeta, "*.csv"))'
      unlink(file{1});
    endfor
    rmdir(carpeta);
  endif
end_unwind_protect
